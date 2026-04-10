use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    #[serde(default)]
    pub last_connected: Option<DateTime<Utc>>,
    #[serde(default)]
    pub default_path: Option<String>,
}

impl ServerConfig {
    pub fn connection_string(&self) -> String {
        let mut s = String::new();
        if let Some(username) = &self.username {
            s.push_str(username);
            s.push('@');
        }
        s.push_str(&self.host);
        if let Some(port) = self.port {
            s.push(':');
            s.push_str(&port.to_string());
        }
        s
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServersFile {
    #[serde(default)]
    pub servers: Vec<ServerConfig>,
}

impl ServersFile {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("devserver")
            .join("servers.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read servers config from {:?}", path))?;

        serde_json::from_str(&content)
            .with_context(|| "Failed to parse servers.json")
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config directory {:?}", parent))?;
        }

        let content = serde_json::to_string_pretty(self)
            .with_context(|| "Failed to serialize servers config")?;

        fs::write(&path, content)
            .with_context(|| format!("Failed to write servers config to {:?}", path))?;

        Ok(())
    }

    pub fn add_server(&mut self, server: ServerConfig) {
        if let Some(existing) = self.servers.iter_mut().find(|s| s.id == server.id) {
            *existing = server;
        } else {
            self.servers.push(server);
        }
    }

    pub fn remove_server(&mut self, id: &str) {
        self.servers.retain(|s| s.id != id);
    }

    pub fn update_last_connected(&mut self, id: &str) {
        if let Some(server) = self.servers.iter_mut().find(|s| s.id == id) {
            server.last_connected = Some(Utc::now());
        }
    }

    pub fn servers_sorted_by_recent(&self) -> Vec<&ServerConfig> {
        let mut servers: Vec<&ServerConfig> = self.servers.iter().collect();
        servers.sort_by(|a, b| {
            match (&b.last_connected, &a.last_connected) {
                (Some(b_time), Some(a_time)) => b_time.cmp(a_time),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.name.cmp(&b.name),
            }
        });
        servers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_string() {
        let server = ServerConfig {
            id: "test".to_string(),
            name: "Test Server".to_string(),
            host: "example.com".to_string(),
            port: Some(2222),
            username: Some("dev".to_string()),
            last_connected: None,
            default_path: None,
        };
        assert_eq!(server.connection_string(), "dev@example.com:2222");
    }

    #[test]
    fn test_serialize_deserialize() {
        let servers = ServersFile {
            servers: vec![
                ServerConfig {
                    id: "prod".to_string(),
                    name: "Production".to_string(),
                    host: "prod.example.com".to_string(),
                    port: None,
                    username: Some("admin".to_string()),
                    last_connected: Some(Utc::now()),
                    default_path: Some("/home/admin/project".to_string()),
                },
            ],
        };

        let json = serde_json::to_string_pretty(&servers).unwrap();
        let parsed: ServersFile = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.servers.len(), 1);
        assert_eq!(parsed.servers[0].name, "Production");
    }
}
