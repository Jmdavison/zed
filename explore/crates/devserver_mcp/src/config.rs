use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct Config {
    pub config_dir: PathBuf,
    servers: Arc<RwLock<ServersFile>>,
}

impl Config {
    pub fn load(config_dir: Option<PathBuf>) -> Result<Self> {
        let config_dir = config_dir.unwrap_or_else(Self::default_config_dir);
        let servers_path = config_dir.join("servers.json");

        let servers = if servers_path.exists() {
            let content = std::fs::read_to_string(&servers_path)
                .with_context(|| format!("Failed to read {:?}", servers_path))?;
            serde_json::from_str(&content).with_context(|| "Failed to parse servers.json")?
        } else {
            ServersFile::default()
        };

        Ok(Self {
            config_dir,
            servers: Arc::new(RwLock::new(servers)),
        })
    }

    fn default_config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("devserver")
    }

    pub async fn servers(&self) -> Vec<ServerConfig> {
        self.servers.read().await.servers.clone()
    }

    pub async fn current_server(&self) -> Option<ServerConfig> {
        let servers = self.servers.read().await;

        if let Some(server) = servers.servers.iter().find(|s| s.default == Some(true)) {
            return Some(server.clone());
        }

        let mut sorted: Vec<_> = servers.servers.iter().collect();
        sorted.sort_by(|a, b| match (&b.last_connected, &a.last_connected) {
            (Some(b_time), Some(a_time)) => b_time.cmp(a_time),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        });

        sorted.first().map(|s| (*s).clone())
    }

    pub async fn get_server(&self, id: &str) -> Option<ServerConfig> {
        self.servers
            .read()
            .await
            .servers
            .iter()
            .find(|s| s.id == id)
            .cloned()
    }

    pub async fn reload(&self) -> Result<()> {
        let servers_path = self.config_dir.join("servers.json");
        if servers_path.exists() {
            let content = tokio::fs::read_to_string(&servers_path).await?;
            let new_servers: ServersFile = serde_json::from_str(&content)?;
            *self.servers.write().await = new_servers;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServersFile {
    #[serde(default)]
    pub servers: Vec<ServerConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub last_connected: Option<DateTime<Utc>>,
    #[serde(default)]
    pub default: Option<bool>,
    #[serde(default)]
    pub default_path: Option<String>,
}

impl ServerConfig {
    pub fn ssh_destination(&self) -> String {
        let mut dest = String::new();
        if let Some(username) = &self.username {
            dest.push_str(username);
            dest.push('@');
        }
        dest.push_str(&self.host);
        dest
    }

    pub fn ssh_port_args(&self) -> Vec<String> {
        self.port
            .map(|p| vec!["-p".to_string(), p.to_string()])
            .unwrap_or_default()
    }
}
