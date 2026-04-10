use std::path::PathBuf;
use std::process::Stdio;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use clap::Parser;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

#[derive(Parser)]
#[command(name = "mcp-proxy")]
#[command(about = "MCP proxy that forwards to remote MemPalace via SSH")]
struct Cli {
    /// Server ID to connect to (uses most recent if not specified)
    #[arg(short, long)]
    server: Option<String>,

    /// Path to servers config file
    #[arg(long, env = "DEVSERVER_CONFIG")]
    config: Option<PathBuf>,

    /// Remote command to run (default: mempalace mcp)
    #[arg(long, default_value = "mempalace mcp")]
    remote_command: String,

    /// SSH binary path
    #[arg(long, default_value = "ssh")]
    ssh_binary: String,

    /// Additional SSH options (e.g., "-i ~/.ssh/devserver")
    #[arg(long)]
    ssh_opts: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ServerConfig {
    id: String,
    name: String,
    host: String,
    port: Option<u16>,
    username: Option<String>,
    #[serde(default)]
    last_connected: Option<DateTime<Utc>>,
    #[serde(default)]
    default: Option<bool>,
}

impl ServerConfig {
    fn ssh_destination(&self) -> String {
        let mut dest = String::new();
        if let Some(username) = &self.username {
            dest.push_str(username);
            dest.push('@');
        }
        dest.push_str(&self.host);
        dest
    }

    fn ssh_port_args(&self) -> Vec<String> {
        if let Some(port) = self.port {
            vec!["-p".to_string(), port.to_string()]
        } else {
            vec![]
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ServersFile {
    #[serde(default)]
    servers: Vec<ServerConfig>,
}

impl ServersFile {
    fn default_config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("devserver")
            .join("servers.json")
    }

    fn load(path: &PathBuf) -> Result<Self> {
        if !path.exists() {
            anyhow::bail!(
                "Config file not found: {:?}\n\
                Create it with at least one server:\n\
                {{\n  \
                  \"servers\": [{{\n    \
                    \"id\": \"my-server\",\n    \
                    \"name\": \"My Dev Server\",\n    \
                    \"host\": \"server.example.com\",\n    \
                    \"username\": \"dev\"\n  \
                  }}]\n\
                }}",
                path
            );
        }

        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config from {:?}", path))?;

        serde_json::from_str(&content).with_context(|| "Failed to parse servers.json")
    }

    fn find_server(&self, server_id: Option<&str>) -> Result<&ServerConfig> {
        if self.servers.is_empty() {
            anyhow::bail!("No servers configured in servers.json");
        }

        if let Some(id) = server_id {
            return self
                .servers
                .iter()
                .find(|s| s.id == id)
                .with_context(|| format!("Server '{}' not found in config", id));
        }

        if let Some(server) = self.servers.iter().find(|s| s.default == Some(true)) {
            return Ok(server);
        }

        let mut servers: Vec<&ServerConfig> = self.servers.iter().collect();
        servers.sort_by(|a, b| match (&b.last_connected, &a.last_connected) {
            (Some(b_time), Some(a_time)) => b_time.cmp(a_time),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        });

        Ok(servers[0])
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let config_path = cli
        .config
        .unwrap_or_else(ServersFile::default_config_path);

    let servers = ServersFile::load(&config_path)?;
    let server = servers.find_server(cli.server.as_deref())?;

    eprintln!(
        "mcp-proxy: connecting to {} ({})",
        server.name, server.host
    );

    let mut ssh_args = vec![
        "-o".to_string(),
        "BatchMode=yes".to_string(),
        "-o".to_string(),
        "StrictHostKeyChecking=accept-new".to_string(),
    ];

    ssh_args.extend(server.ssh_port_args());

    if let Some(opts) = &cli.ssh_opts {
        ssh_args.extend(opts.split_whitespace().map(String::from));
    }

    ssh_args.push(server.ssh_destination());
    ssh_args.push(cli.remote_command.clone());

    let mut child = Command::new(&cli.ssh_binary)
        .args(&ssh_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .with_context(|| format!("Failed to spawn SSH: {} {:?}", cli.ssh_binary, ssh_args))?;

    let mut child_stdin = child.stdin.take().context("Failed to get child stdin")?;
    let child_stdout = child.stdout.take().context("Failed to get child stdout")?;

    let stdin_task = tokio::spawn(async move {
        let stdin = tokio::io::stdin();
        let mut reader = BufReader::new(stdin);
        let mut line = String::new();

        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) => break,
                Ok(_) => {
                    if child_stdin.write_all(line.as_bytes()).await.is_err() {
                        break;
                    }
                    if child_stdin.flush().await.is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    let stdout_task = tokio::spawn(async move {
        let mut reader = BufReader::new(child_stdout);
        let mut stdout = tokio::io::stdout();
        let mut line = String::new();

        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) => break,
                Ok(_) => {
                    if stdout.write_all(line.as_bytes()).await.is_err() {
                        break;
                    }
                    if stdout.flush().await.is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    tokio::select! {
        _ = stdin_task => {}
        _ = stdout_task => {}
        status = child.wait() => {
            if let Ok(status) = status {
                if !status.success() {
                    eprintln!("mcp-proxy: SSH exited with status {}", status);
                }
            }
        }
    }

    Ok(())
}
