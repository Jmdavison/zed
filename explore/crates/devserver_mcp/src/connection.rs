use std::process::Stdio;

use anyhow::{Context, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

use crate::config::{Config, ServerConfig};

pub struct ConnectionManager {
    config: Config,
    mempalace_process: RwLock<Option<MemPalaceConnection>>,
}

struct MemPalaceConnection {
    server_id: String,
    child: Child,
}

impl ConnectionManager {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            mempalace_process: RwLock::new(None),
        }
    }

    pub async fn current_server(&self) -> Option<ServerConfig> {
        self.config.current_server().await
    }

    pub async fn list_servers(&self) -> Vec<ServerConfig> {
        self.config.servers().await
    }

    pub async fn get_server(&self, id: &str) -> Option<ServerConfig> {
        self.config.get_server(id).await
    }

    pub async fn ensure_mempalace_connected(&self) -> Result<()> {
        let server = self
            .config
            .current_server()
            .await
            .context("No server configured")?;

        let mut guard = self.mempalace_process.write().await;

        let needs_reconnect = match guard.as_ref() {
            Some(conn) => conn.server_id != server.id,
            None => true,
        };

        if needs_reconnect {
            if let Some(mut old_conn) = guard.take() {
                info!("Disconnecting from previous MemPalace");
                let _ = old_conn.child.kill().await;
            }

            info!("Connecting to MemPalace on {}", server.name);
            let child = spawn_mempalace_ssh(&server).await?;
            *guard = Some(MemPalaceConnection {
                server_id: server.id.clone(),
                child,
            });
        }

        Ok(())
    }

    pub async fn mempalace_request(&self, request: &str) -> Result<String> {
        self.ensure_mempalace_connected().await?;

        let mut guard = self.mempalace_process.write().await;
        let conn = guard.as_mut().context("MemPalace not connected")?;

        let stdin = conn
            .child
            .stdin
            .as_mut()
            .context("MemPalace stdin unavailable")?;

        stdin.write_all(request.as_bytes()).await?;
        stdin.write_all(b"\n").await?;
        stdin.flush().await?;

        let stdout = conn
            .child
            .stdout
            .as_mut()
            .context("MemPalace stdout unavailable")?;

        let mut reader = BufReader::new(stdout);
        let mut response = String::new();
        reader.read_line(&mut response).await?;

        Ok(response)
    }

    pub async fn run_remote_command(&self, command: &str) -> Result<String> {
        let server = self
            .config
            .current_server()
            .await
            .context("No server configured")?;

        debug!("Running remote command on {}: {}", server.name, command);

        let mut ssh_args = vec![
            "-o".to_string(),
            "BatchMode=yes".to_string(),
            "-o".to_string(),
            "StrictHostKeyChecking=accept-new".to_string(),
        ];
        ssh_args.extend(server.ssh_port_args());
        ssh_args.push(server.ssh_destination());
        ssh_args.push(command.to_string());

        let output = Command::new("ssh")
            .args(&ssh_args)
            .output()
            .await
            .context("Failed to run SSH command")?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Command failed: {}", stderr)
        }
    }

    pub async fn disconnect(&self) {
        let mut guard = self.mempalace_process.write().await;
        if let Some(mut conn) = guard.take() {
            info!("Disconnecting MemPalace");
            let _ = conn.child.kill().await;
        }
    }
}

async fn spawn_mempalace_ssh(server: &ServerConfig) -> Result<Child> {
    let mut ssh_args = vec![
        "-o".to_string(),
        "BatchMode=yes".to_string(),
        "-o".to_string(),
        "StrictHostKeyChecking=accept-new".to_string(),
        "-o".to_string(),
        "ServerAliveInterval=30".to_string(),
    ];
    ssh_args.extend(server.ssh_port_args());
    ssh_args.push(server.ssh_destination());
    ssh_args.push("mempalace mcp".to_string());

    let child = Command::new("ssh")
        .args(&ssh_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn SSH for MemPalace")?;

    Ok(child)
}

impl Drop for ConnectionManager {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.mempalace_process.try_write() {
            if let Some(mut conn) = guard.take() {
                let _ = conn.child.start_kill();
            }
        }
    }
}
