use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_BASE: &str = "https://api.digitalocean.com/v2";
const DEVSERVER_TAG: &str = "devserver";

pub struct DigitalOceanClient {
    client: Client,
    token: String,
}

#[derive(Debug, Clone)]
pub struct DropletSize {
    pub slug: String,
    pub vcpus: u32,
    pub memory: String,
}

impl DropletSize {
    pub fn from_slug(slug: &str) -> Self {
        let (vcpus, memory) = match slug {
            "s-1vcpu-2gb" => (1, "2GB"),
            "s-2vcpu-4gb" => (2, "4GB"),
            "s-4vcpu-8gb" => (4, "8GB"),
            "s-8vcpu-16gb" => (8, "16GB"),
            _ => (0, "unknown"),
        };
        Self {
            slug: slug.to_string(),
            vcpus,
            memory: memory.to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Droplet {
    pub id: i64,
    pub name: String,
    pub status: String,
    pub size_slug: String,
    pub region: Region,
    pub networks: Networks,
}

impl Droplet {
    pub fn public_ipv4(&self) -> Option<String> {
        self.networks
            .v4
            .iter()
            .find(|n| n.network_type == "public")
            .map(|n| n.ip_address.clone())
    }
}

#[derive(Debug, Deserialize)]
pub struct Region {
    pub slug: String,
}

#[derive(Debug, Deserialize)]
pub struct Networks {
    pub v4: Vec<NetworkV4>,
}

#[derive(Debug, Deserialize)]
pub struct NetworkV4 {
    pub ip_address: String,
    #[serde(rename = "type")]
    pub network_type: String,
}

#[derive(Debug, Deserialize)]
pub struct SshKey {
    pub id: i64,
    pub name: String,
    pub fingerprint: String,
    pub public_key: Option<String>,
}

#[derive(Debug, Serialize)]
struct CreateDropletRequest {
    name: String,
    region: String,
    size: String,
    image: String,
    ssh_keys: Vec<i64>,
    tags: Vec<String>,
    user_data: String,
}

#[derive(Debug, Deserialize)]
struct DropletResponse {
    droplet: Droplet,
}

#[derive(Debug, Deserialize)]
struct DropletsResponse {
    droplets: Vec<Droplet>,
}

#[derive(Debug, Deserialize)]
struct SshKeysResponse {
    ssh_keys: Vec<SshKey>,
}

#[derive(Debug, Deserialize)]
struct SshKeyResponse {
    ssh_key: SshKey,
}

impl DigitalOceanClient {
    pub fn new(token: &str) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            token: token.to_string(),
        }
    }

    pub async fn create_droplet(
        &self,
        name: &str,
        size: &str,
        region: &str,
        ssh_keys: &[i64],
        user_data: &str,
    ) -> Result<Droplet> {
        let request = CreateDropletRequest {
            name: name.to_string(),
            region: region.to_string(),
            size: size.to_string(),
            image: "ubuntu-24-04-x64".to_string(),
            ssh_keys: ssh_keys.to_vec(),
            tags: vec![DEVSERVER_TAG.to_string()],
            user_data: user_data.to_string(),
        };

        let response = self
            .client
            .post(format!("{}/droplets", API_BASE))
            .bearer_auth(&self.token)
            .json(&request)
            .send()
            .await
            .context("Failed to send create droplet request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to create droplet: {} - {}", status, body);
        }

        let result: DropletResponse = response
            .json()
            .await
            .context("Failed to parse create droplet response")?;

        Ok(result.droplet)
    }

    pub async fn get_droplet(&self, id: i64) -> Result<Droplet> {
        let response = self
            .client
            .get(format!("{}/droplets/{}", API_BASE, id))
            .bearer_auth(&self.token)
            .send()
            .await
            .context("Failed to send get droplet request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to get droplet: {} - {}", status, body);
        }

        let result: DropletResponse = response
            .json()
            .await
            .context("Failed to parse get droplet response")?;

        Ok(result.droplet)
    }

    pub async fn wait_for_ip(&self, id: i64) -> Result<Droplet> {
        for _ in 0..60 {
            let droplet = self.get_droplet(id).await?;
            if droplet.public_ipv4().is_some() {
                return Ok(droplet);
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        anyhow::bail!("Timed out waiting for droplet IP address")
    }

    pub async fn destroy_droplet(&self, id: i64) -> Result<()> {
        let response = self
            .client
            .delete(format!("{}/droplets/{}", API_BASE, id))
            .bearer_auth(&self.token)
            .send()
            .await
            .context("Failed to send destroy droplet request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to destroy droplet: {} - {}", status, body);
        }

        Ok(())
    }

    pub async fn list_droplets(&self) -> Result<Vec<Droplet>> {
        let response = self
            .client
            .get(format!("{}/droplets?tag_name={}", API_BASE, DEVSERVER_TAG))
            .bearer_auth(&self.token)
            .send()
            .await
            .context("Failed to send list droplets request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to list droplets: {} - {}", status, body);
        }

        let result: DropletsResponse = response
            .json()
            .await
            .context("Failed to parse list droplets response")?;

        Ok(result.droplets)
    }

    pub async fn list_ssh_keys(&self) -> Result<Vec<SshKey>> {
        let response = self
            .client
            .get(format!("{}/account/keys", API_BASE))
            .bearer_auth(&self.token)
            .send()
            .await
            .context("Failed to send list SSH keys request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to list SSH keys: {} - {}", status, body);
        }

        let result: SshKeysResponse = response
            .json()
            .await
            .context("Failed to parse list SSH keys response")?;

        Ok(result.ssh_keys)
    }

    pub async fn get_ssh_key(&self, id: i64) -> Result<SshKey> {
        let response = self
            .client
            .get(format!("{}/account/keys/{}", API_BASE, id))
            .bearer_auth(&self.token)
            .send()
            .await
            .context("Failed to send get SSH key request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to get SSH key: {} - {}", status, body);
        }

        let result: SshKeyResponse = response
            .json()
            .await
            .context("Failed to parse get SSH key response")?;

        Ok(result.ssh_key)
    }
}
