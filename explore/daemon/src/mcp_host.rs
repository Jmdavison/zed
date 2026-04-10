use std::process::Stdio;

use anyhow::{Context, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tracing::info;

pub struct McpHost {
    mempalace_db: String,
    process: Mutex<Option<McpProcess>>,
    test_mode: bool,
}

struct McpProcess {
    child: Child,
}

impl McpHost {
    pub fn new(mempalace_db: &str, test_mode: bool) -> Result<Self> {
        Ok(Self {
            mempalace_db: mempalace_db.to_string(),
            process: Mutex::new(None),
            test_mode,
        })
    }

    pub async fn start(&self) -> Result<()> {
        let mut process_guard = self.process.lock().await;

        if process_guard.is_some() {
            info!("MCP host already running");
            return Ok(());
        }

        info!("Starting MemPalace MCP server at {}", self.mempalace_db);

        let child = Command::new("mempalace")
            .arg("mcp")
            .env("MEMPALACE_DB", &self.mempalace_db)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to start MemPalace MCP server")?;

        *process_guard = Some(McpProcess { child });

        info!("MemPalace MCP server started");
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        let mut process_guard = self.process.lock().await;

        if let Some(mut process) = process_guard.take() {
            info!("Stopping MemPalace MCP server");
            process.child.kill().await?;
        }

        Ok(())
    }

    pub async fn handle_request(&self, request: &str) -> Result<String> {
        if self.test_mode {
            info!("Test mode: mocking MCP response for request");
            let mock_response = serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "message": "Mock MCP response",
                    "request_received": request
                }
            });
            return Ok(mock_response.to_string());
        }

        let mut process_guard = self.process.lock().await;

        let process = process_guard
            .as_mut()
            .context("MCP server not running")?;

        let stdin = process
            .child
            .stdin
            .as_mut()
            .context("MCP process stdin not available")?;

        stdin.write_all(request.as_bytes()).await?;
        stdin.write_all(b"\n").await?;

        let stdout = process
            .child
            .stdout
            .as_mut()
            .context("MCP process stdout not available")?;

        let mut reader = BufReader::new(stdout);
        let mut response = String::new();
        reader.read_line(&mut response).await?;

        Ok(response)
    }

    pub async fn is_running(&self) -> bool {
        let process_guard = self.process.lock().await;
        if let Some(process) = process_guard.as_ref() {
            process.child.id().is_some()
        } else {
            false
        }
    }
}

impl Drop for McpHost {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.process.try_lock() {
            if let Some(mut process) = guard.take() {
                let _ = process.child.start_kill();
            }
        }
    }
}
