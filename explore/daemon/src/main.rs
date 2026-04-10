use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::info;

mod activity;
mod connection;
mod mcp_host;

use activity::ActivityTracker;
use connection::ConnectionManager;
use mcp_host::McpHost;

#[derive(Parser)]
#[command(name = "devserver-daemon")]
#[command(about = "Development server daemon with MCP hosting")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the daemon
    Run {
        /// Port to listen on for client connections
        #[arg(short, long, default_value = "2222")]
        port: u16,

        /// Path to Zed remote server binary
        #[arg(long, default_value = "/opt/devserver/zed-remote-server")]
        zed_remote_path: String,

        /// Path to MemPalace database
        #[arg(long, default_value = "/data/mempalace")]
        mempalace_db: String,

        /// Idle timeout in hours before auto-sleep (0 = disabled)
        #[arg(long, default_value = "48")]
        idle_timeout_hours: u64,

        /// Run in test mode (mock external dependencies)
        #[arg(long)]
        test_mode: bool,
    },
    /// Print version
    Version,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("devserver_daemon=info".parse()?),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Run {
            port,
            zed_remote_path,
            mempalace_db,
            idle_timeout_hours,
            test_mode,
        } => {
            run_daemon(port, zed_remote_path, mempalace_db, idle_timeout_hours, test_mode).await
        }
        Commands::Version => {
            println!("devserver-daemon {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}

async fn run_daemon(
    port: u16,
    zed_remote_path: String,
    mempalace_db: String,
    idle_timeout_hours: u64,
    test_mode: bool,
) -> Result<()> {
    info!("Starting devserver-daemon on port {}", port);

    if test_mode {
        info!("Running in TEST MODE - external dependencies mocked");
    }

    let activity_tracker = ActivityTracker::new(idle_timeout_hours);
    let mcp_host = McpHost::new(&mempalace_db, test_mode)?;

    if !test_mode {
        mcp_host.start().await?;
        info!("MemPalace MCP server started");
    }

    activity_tracker
        .start_monitoring(|| {
            info!("Server idle timeout reached, would initiate auto-sleep");
        })
        .await;

    let connection_manager =
        ConnectionManager::new(zed_remote_path, activity_tracker, mcp_host, test_mode);

    info!("Daemon initialized, accepting connections...");
    connection_manager.run(port).await
}
