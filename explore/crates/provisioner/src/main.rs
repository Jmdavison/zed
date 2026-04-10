mod cloud_init;
mod digital_ocean;

use anyhow::Result;
use clap::{Parser, Subcommand};
use comfy_table::{presets::UTF8_FULL, Table};
use dialoguer::Confirm;
use digital_ocean::{DigitalOceanClient, DropletSize};
use std::process::Command;

#[derive(Parser)]
#[command(name = "provisioner")]
#[command(about = "CLI tool for managing Digital Ocean dev server droplets")]
struct Cli {
    /// Digital Ocean API token (or set DO_API_TOKEN env var)
    #[arg(long, env = "DO_API_TOKEN", global = true)]
    token: Option<String>,

    /// Default region for new droplets
    #[arg(long, env = "DO_REGION", default_value = "nyc1", global = true)]
    region: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new dev server droplet
    Create {
        /// Name for the droplet
        #[arg(short, long)]
        name: String,

        /// Droplet size (default: s-2vcpu-4gb)
        #[arg(short, long, default_value = "s-2vcpu-4gb")]
        size: String,

        /// SSH key ID to add to the droplet
        #[arg(long, env = "DO_SSH_KEY_ID")]
        ssh_key_id: Option<i64>,

        /// Docker image tag (default: latest)
        #[arg(long, default_value = "latest")]
        image_tag: String,

        /// Override region for this droplet
        #[arg(long)]
        region: Option<String>,
    },

    /// Destroy an existing droplet
    Destroy {
        /// Droplet ID to destroy
        id: i64,

        /// Skip confirmation prompt
        #[arg(short, long)]
        force: bool,
    },

    /// List all dev server droplets
    List,

    /// SSH into a droplet
    Ssh {
        /// Droplet ID to connect to
        id: i64,

        /// Username (default: dev)
        #[arg(short, long, default_value = "dev")]
        user: String,
    },

    /// List available SSH keys
    Keys,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let token = cli.token.ok_or_else(|| {
        anyhow::anyhow!("Digital Ocean API token required. Set DO_API_TOKEN env var or use --token")
    })?;
    let client = DigitalOceanClient::new(&token);

    match cli.command {
        Commands::Create {
            name,
            size,
            ssh_key_id,
            image_tag,
            region,
        } => {
            cmd_create(&client, &name, &size, ssh_key_id, &image_tag, region.as_deref().unwrap_or(&cli.region)).await?;
        }
        Commands::Destroy { id, force } => {
            cmd_destroy(&client, id, force).await?;
        }
        Commands::List => {
            cmd_list(&client).await?;
        }
        Commands::Ssh { id, user } => {
            cmd_ssh(&client, id, &user).await?;
        }
        Commands::Keys => {
            cmd_keys(&client).await?;
        }
    }

    Ok(())
}

async fn cmd_create(
    client: &DigitalOceanClient,
    name: &str,
    size: &str,
    ssh_key_id: Option<i64>,
    image_tag: &str,
    region: &str,
) -> Result<()> {
    let size = DropletSize::from_slug(size);

    let ssh_key_id = ssh_key_id.ok_or_else(|| {
        anyhow::anyhow!("SSH key ID required. Set DO_SSH_KEY_ID env var or use --ssh-key-id")
    })?;

    println!("Fetching SSH public key...");
    let ssh_key = client.get_ssh_key(ssh_key_id).await?;
    let ssh_public_key = ssh_key.public_key.as_ref().ok_or_else(|| {
        anyhow::anyhow!("SSH key {} has no public key", ssh_key_id)
    })?;

    let user_data = cloud_init::generate_cloud_init(ssh_public_key, image_tag);

    println!("Creating droplet '{}'...", name);
    println!("  Region: {}", region);
    println!("  Size: {} ({} vCPU, {} RAM)", size.slug, size.vcpus, size.memory);
    println!("  Image: jacobdavison12/devserver:{}", image_tag);

    let ssh_keys = vec![ssh_key_id];
    let droplet = client
        .create_droplet(name, &size.slug, region, &ssh_keys, &user_data)
        .await?;

    println!("Droplet created with ID: {}", droplet.id);
    println!("Waiting for IP address...");

    let droplet = client.wait_for_ip(droplet.id).await?;

    if let Some(ip) = droplet.public_ipv4() {
        println!();
        println!("Droplet ready!");
        println!("  ID: {}", droplet.id);
        println!("  IP: {}", ip);
        println!();
        println!("Connect with: ssh dev@{}", ip);
    } else {
        println!("Warning: No public IP assigned");
    }

    Ok(())
}

async fn cmd_destroy(client: &DigitalOceanClient, id: i64, force: bool) -> Result<()> {
    let droplet = client.get_droplet(id).await?;

    if !force {
        let confirm = Confirm::new()
            .with_prompt(format!(
                "Are you sure you want to destroy droplet '{}' (ID: {})?",
                droplet.name, droplet.id
            ))
            .default(false)
            .interact()?;

        if !confirm {
            println!("Aborted.");
            return Ok(());
        }
    }

    println!("Destroying droplet {}...", id);
    client.destroy_droplet(id).await?;
    println!("Droplet destroyed.");

    Ok(())
}

async fn cmd_list(client: &DigitalOceanClient) -> Result<()> {
    let droplets = client.list_droplets().await?;

    if droplets.is_empty() {
        println!("No dev server droplets found.");
        return Ok(());
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "Name", "Status", "IP", "Region", "Size"]);

    for droplet in droplets {
        let ip = droplet.public_ipv4().unwrap_or_else(|| "-".to_string());
        table.add_row(vec![
            droplet.id.to_string(),
            droplet.name,
            droplet.status,
            ip,
            droplet.region.slug,
            droplet.size_slug,
        ]);
    }

    println!("{table}");

    Ok(())
}

async fn cmd_ssh(client: &DigitalOceanClient, id: i64, user: &str) -> Result<()> {
    let droplet = client.get_droplet(id).await?;

    let ip = droplet
        .public_ipv4()
        .ok_or_else(|| anyhow::anyhow!("Droplet has no public IP address"))?;

    println!("Connecting to {}@{}...", user, ip);

    let status = Command::new("ssh")
        .arg(format!("{}@{}", user, ip))
        .status()?;

    if !status.success() {
        anyhow::bail!("SSH connection failed");
    }

    Ok(())
}

async fn cmd_keys(client: &DigitalOceanClient) -> Result<()> {
    let keys = client.list_ssh_keys().await?;

    if keys.is_empty() {
        println!("No SSH keys found.");
        return Ok(());
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "Name", "Fingerprint"]);

    for key in keys {
        table.add_row(vec![key.id.to_string(), key.name, key.fingerprint]);
    }

    println!("{table}");

    Ok(())
}
