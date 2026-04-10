mod config;
mod connection;
mod mcp;
mod tools;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tracing::{debug, error, info};

use config::Config;
use connection::ConnectionManager;
use mcp::{McpRequest, McpResponse, ServerCapabilities, ServerInfo};
use tools::ToolRegistry;

#[derive(Parser)]
#[command(name = "devserver-mcp")]
#[command(about = "Unified MCP server for dev server agents")]
struct Cli {
    /// Path to config directory
    #[arg(long, env = "DEVSERVER_CONFIG_DIR")]
    config_dir: Option<PathBuf>,

    /// Enable debug logging
    #[arg(long, short)]
    debug: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let filter = if cli.debug {
        "devserver_mcp=debug"
    } else {
        "devserver_mcp=info"
    };

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(filter.parse()?),
        )
        .with_writer(std::io::stderr)
        .init();

    info!("Starting devserver-mcp");

    let config = Config::load(cli.config_dir)?;
    let connection_manager = ConnectionManager::new(config.clone());
    let tool_registry = ToolRegistry::new(connection_manager);

    run_mcp_server(tool_registry).await
}

async fn run_mcp_server(tool_registry: ToolRegistry) -> Result<()> {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut reader = BufReader::new(stdin);
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => {
                debug!("EOF received, shutting down");
                break;
            }
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                debug!("Received: {}", trimmed);

                let response = match serde_json::from_str::<McpRequest>(trimmed) {
                    Ok(request) => handle_request(&tool_registry, request).await,
                    Err(e) => {
                        error!("Failed to parse request: {}", e);
                        McpResponse::error(-32700, format!("Parse error: {}", e), None)
                    }
                };

                let response_json = serde_json::to_string(&response)?;
                debug!("Sending: {}", response_json);

                stdout.write_all(response_json.as_bytes()).await?;
                stdout.write_all(b"\n").await?;
                stdout.flush().await?;
            }
            Err(e) => {
                error!("Read error: {}", e);
                break;
            }
        }
    }

    Ok(())
}

async fn handle_request(registry: &ToolRegistry, request: McpRequest) -> McpResponse {
    let id = request.id.clone();

    match request.method.as_str() {
        "initialize" => {
            let info = ServerInfo {
                name: "devserver-mcp".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            };
            let capabilities = ServerCapabilities {
                tools: Some(serde_json::json!({})),
            };
            McpResponse::success(
                id,
                serde_json::json!({
                    "protocolVersion": "2024-11-05",
                    "serverInfo": info,
                    "capabilities": capabilities,
                }),
            )
        }

        "notifications/initialized" => {
            info!("Client initialized");
            McpResponse::success(id, serde_json::json!({}))
        }

        "tools/list" => {
            let tools = registry.list_tools();
            McpResponse::success(id, serde_json::json!({ "tools": tools }))
        }

        "tools/call" => {
            let params = request.params.unwrap_or_default();
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let arguments = params.get("arguments").cloned().unwrap_or_default();

            match registry.call_tool(tool_name, arguments).await {
                Ok(result) => McpResponse::success(
                    id,
                    serde_json::json!({
                        "content": [{ "type": "text", "text": result }]
                    }),
                ),
                Err(e) => McpResponse::error(-32000, e.to_string(), id),
            }
        }

        method => {
            error!("Unknown method: {}", method);
            McpResponse::error(-32601, format!("Method not found: {}", method), id)
        }
    }
}
