use std::collections::HashMap;
use std::net::SocketAddr;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, RwLock};
use tracing::{error, info};

use crate::activity::ActivityTracker;
use crate::mcp_host::McpHost;

static NEXT_CLIENT_ID: AtomicU64 = AtomicU64::new(1);

pub struct ClientInfo {
    pub addr: SocketAddr,
    pub user_id: Option<String>,
}

pub struct ConnectionManager {
    zed_remote_path: String,
    activity_tracker: ActivityTracker,
    mcp_host: Arc<McpHost>,
    connections: Arc<RwLock<HashMap<u64, ClientInfo>>>,
    test_mode: bool,
}

impl ConnectionManager {
    pub fn new(
        zed_remote_path: String,
        activity_tracker: ActivityTracker,
        mcp_host: McpHost,
        test_mode: bool,
    ) -> Self {
        Self {
            zed_remote_path,
            activity_tracker,
            mcp_host: Arc::new(mcp_host),
            connections: Arc::new(RwLock::new(HashMap::new())),
            test_mode,
        }
    }

    pub async fn run(&self, port: u16) -> Result<()> {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port))
            .await
            .context("Failed to bind to port")?;

        info!("Listening on 0.0.0.0:{}", port);

        let shutdown = tokio::signal::ctrl_c();
        tokio::pin!(shutdown);

        loop {
            tokio::select! {
                result = listener.accept() => {
                    match result {
                        Ok((stream, addr)) => {
                            self.activity_tracker.record_activity();
                            self.handle_new_connection(stream, addr).await;
                        }
                        Err(e) => {
                            error!("Failed to accept connection: {}", e);
                        }
                    }
                }
                _ = &mut shutdown => {
                    info!("Shutdown signal received, closing connections...");
                    self.shutdown_all().await;
                    break;
                }
            }
        }

        Ok(())
    }

    async fn handle_new_connection(&self, stream: TcpStream, addr: SocketAddr) {
        info!("New connection from {}", addr);

        let client_id = NEXT_CLIENT_ID.fetch_add(1, Ordering::SeqCst);
        let client_info = ClientInfo {
            addr,
            user_id: None,
        };

        self.connections.write().await.insert(client_id, client_info);

        let zed_remote_path = self.zed_remote_path.clone();
        let activity_tracker = self.activity_tracker.clone();
        let mcp_host = self.mcp_host.clone();
        let connections = self.connections.clone();
        let test_mode = self.test_mode;

        tokio::spawn(async move {
            let result =
                handle_client(stream, client_id, &zed_remote_path, activity_tracker, mcp_host, connections.clone(), test_mode)
                    .await;

            if let Err(e) = result {
                error!("Client {} error: {}", client_id, e);
            }

            connections.write().await.remove(&client_id);
            info!("Client {} disconnected", client_id);
        });
    }

    async fn shutdown_all(&self) {
        let mut connections = self.connections.write().await;
        info!("Shutting down {} clients", connections.len());
        connections.clear();
    }

    pub async fn connected_clients(&self) -> Vec<(u64, SocketAddr)> {
        self.connections
            .read()
            .await
            .iter()
            .map(|(id, c)| (*id, c.addr))
            .collect()
    }
}

async fn handle_client(
    mut stream: TcpStream,
    client_id: u64,
    zed_remote_path: &str,
    activity_tracker: ActivityTracker,
    mcp_host: Arc<McpHost>,
    connections: Arc<RwLock<HashMap<u64, ClientInfo>>>,
    test_mode: bool,
) -> Result<()> {
    let (mut read_half, mut write_half) = stream.split();
    let mut reader = BufReader::new(&mut read_half);

    let mut line = String::new();
    reader.read_line(&mut line).await?;
    let handshake: ClientHandshake = serde_json::from_str(line.trim())?;

    info!(
        "Client {} authenticated as user: {:?}",
        client_id, handshake.user_id
    );

    if let Some(user_id) = &handshake.user_id {
        if let Some(client_info) = connections.write().await.get_mut(&client_id) {
            client_info.user_id = Some(user_id.clone());
        }
    }

    let response = ServerHandshake {
        version: env!("CARGO_PKG_VERSION").to_string(),
        capabilities: vec!["zed-remote".to_string(), "mcp".to_string()],
    };
    let response_json = serde_json::to_string(&response)?;
    write_half.write_all(response_json.as_bytes()).await?;
    write_half.write_all(b"\n").await?;

    let mut zed_process = if test_mode {
        None
    } else {
        Some(spawn_zed_remote_server(zed_remote_path).await?)
    };

    let (_mcp_tx, mut mcp_rx) = mpsc::channel::<String>(100);

    loop {
        let mut line = String::new();
        tokio::select! {
            result = reader.read_line(&mut line) => {
                match result {
                    Ok(0) => break, // EOF
                    Ok(_) => {
                        activity_tracker.record_activity();

                        let msg: ClientMessage = serde_json::from_str(line.trim())?;
                        match msg {
                            ClientMessage::ZedRpc { data } => {
                                if let Some(ref mut process) = zed_process {
                                    if let Some(stdin) = process.stdin.as_mut() {
                                        stdin.write_all(data.as_bytes()).await?;
                                        stdin.write_all(b"\n").await?;
                                    }
                                } else if test_mode {
                                    info!("Test mode: received ZedRpc message (not forwarding)");
                                    let msg = ServerMessage::ZedRpcResponse {
                                        data: format!("{{\"mock\": true, \"received\": {}}}", data.len()),
                                    };
                                    let json = serde_json::to_string(&msg)?;
                                    write_half.write_all(json.as_bytes()).await?;
                                    write_half.write_all(b"\n").await?;
                                }
                            }
                            ClientMessage::McpRequest { request } => {
                                let response = mcp_host.handle_request(&request).await?;
                                let msg = ServerMessage::McpResponse { response };
                                let json = serde_json::to_string(&msg)?;
                                write_half.write_all(json.as_bytes()).await?;
                                write_half.write_all(b"\n").await?;
                            }
                            ClientMessage::Ping => {
                                let msg = ServerMessage::Pong;
                                let json = serde_json::to_string(&msg)?;
                                write_half.write_all(json.as_bytes()).await?;
                                write_half.write_all(b"\n").await?;
                            }
                        }
                    }
                    Err(e) => {
                        error!("Read error: {}", e);
                        break;
                    }
                }
            }

            Some(mcp_msg) = mcp_rx.recv() => {
                let msg = ServerMessage::McpNotification { notification: mcp_msg };
                let json = serde_json::to_string(&msg)?;
                write_half.write_all(json.as_bytes()).await?;
                write_half.write_all(b"\n").await?;
            }
        }
    }

    if let Some(mut process) = zed_process {
        let _ = process.kill().await;
    }
    Ok(())
}

async fn spawn_zed_remote_server(path: &str) -> Result<Child> {
    let process = Command::new(path)
        .arg("run")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn Zed remote server")?;

    info!("Spawned Zed remote server process");
    Ok(process)
}

#[derive(serde::Deserialize)]
struct ClientHandshake {
    user_id: Option<String>,
    token: Option<String>,
}

#[derive(serde::Serialize)]
struct ServerHandshake {
    version: String,
    capabilities: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(tag = "type")]
enum ClientMessage {
    ZedRpc { data: String },
    McpRequest { request: String },
    Ping,
}

#[derive(serde::Serialize)]
#[serde(tag = "type")]
enum ServerMessage {
    ZedRpcResponse { data: String },
    McpResponse { response: String },
    McpNotification { notification: String },
    Pong,
}
