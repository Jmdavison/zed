# Project: Shared Dev Environment Platform

A purpose-built development platform with thin clients connecting to shared dev servers, integrated AI agents, and collective team memory.

---

## Vision

Developers run a lightweight local app that connects to shared development servers. Each developer uses their own Claude subscription, but all agents share access to a centralized MemPalace - creating a collective team intelligence that learns and grows.

---

## Phase Overview

| Phase | Name | Focus |
|-------|------|-------|
| 0 | Server Infrastructure | Dev server provisioning, lifecycle, access |
| 1 | Thin Client Core | Stripped Zed, remote connection, basic editing |
| 2 | AI Integration | Claude auth, MCP proxy, MemPalace connection |
| 3 | UX Polish | Onboarding, server management UI, team features |
| 4 | Advanced Features | Multi-server, permissions, enterprise |

---

# Phase 0: Shared Server Infrastructure

This is the foundation. Without reliable, easy-to-provision dev servers, nothing else works.

## Architecture (Decided)

**Hosting:** Dedicated Digital Ocean droplet per team, direct connection (public IP + firewall)

### Server Lifecycle

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   CREATE    │────►│   RUNNING   │────►│  SLEEPING   │────►│  DESTROYED  │
└─────────────┘     └─────────────┘     └─────────────┘     └─────────────┘
                          │                   │
                          │    wake on        │
                          │◄──connect─────────┘
                          │
                          ▼
                    ┌─────────────┐
                    │  SNAPSHOT   │ (for fast restore)
                    └─────────────┘
```

**States:**
- **Creating** - Provisioning VM, installing dependencies, cloning repos
- **Running** - Active, devs connected, full resources
- **Sleeping** - Suspended to reduce costs, state preserved
- **Snapshot** - Saved state for fast clone/restore
- **Destroyed** - Terminated, resources freed

### Server Components

```
┌─────────────────────────────────────────────────────────────────┐
│                      DEV SERVER INSTANCE                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    CORE SERVICES                          │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐   │   │
│  │  │   Zed       │  │  MemPalace  │  │   Connection    │   │   │
│  │  │   Remote    │  │  MCP Server │  │   Manager       │   │   │
│  │  │   Server    │  │             │  │                 │   │   │
│  │  └─────────────┘  └─────────────┘  └─────────────────┘   │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    DEV ENVIRONMENT                        │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐   │   │
│  │  │   Project   │  │    LSP      │  │   Build Tools   │   │   │
│  │  │   Files     │  │   Servers   │  │   (cargo, npm)  │   │   │
│  │  └─────────────┘  └─────────────┘  └─────────────────┘   │   │
│  │                                                           │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐   │   │
│  │  │    Git      │  │  Terminal   │  │   Debugger      │   │   │
│  │  │             │  │   (PTY)     │  │   (DAP)         │   │   │
│  │  └─────────────┘  └─────────────┘  └─────────────────┘   │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    DATA STORAGE                           │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐   │   │
│  │  │  MemPalace  │  │   Project   │  │   User          │   │   │
│  │  │  DB (Chroma │  │   Database  │  │   Sessions      │   │   │
│  │  │  + SQLite)  │  │             │  │                 │   │   │
│  │  └─────────────┘  └─────────────┘  └─────────────────┘   │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### Provisioning Flow

```
User clicks "New Dev Server"
           │
           ▼
┌─────────────────────────────┐
│  Select Configuration       │
│  - Size (CPU/RAM/Disk)      │
│  - Region                   │
│  - Base image               │
│  - Git repos to clone       │
└─────────────────────────────┘
           │
           ▼
┌─────────────────────────────┐
│  Provision Infrastructure   │
│  - Spin up VM/container     │
│  - Configure networking     │
│  - Set up SSH keys          │
└─────────────────────────────┘
           │
           ▼
┌─────────────────────────────┐
│  Bootstrap Environment      │
│  - Install base tools       │
│  - Clone repositories       │
│  - Install dependencies     │
│  - Start core services      │
└─────────────────────────────┘
           │
           ▼
┌─────────────────────────────┐
│  Initialize MemPalace       │
│  - Create DB                │
│  - Seed with project docs   │
│  - Start MCP server         │
└─────────────────────────────┘
           │
           ▼
┌─────────────────────────────┐
│  Ready for Connections      │
│  - Return connection URL    │
│  - Client can now connect   │
└─────────────────────────────┘
```

### Access & Authentication

**Layers:**

1. **Server Access**
   - SSH keys (managed by platform)
   - Or token-based auth over WebSocket

2. **Project Access**
   - Per-server permissions
   - Role-based: Owner, Admin, Developer, Viewer

3. **MemPalace Access**
   - Shared by default within server
   - Optional: per-user memory partitions

```
┌─────────────────────────────────────────────────────────┐
│                    CONTROL PLANE                         │
│  ┌─────────────────┐  ┌─────────────────────────────┐   │
│  │  User Accounts  │  │  Server Registry            │   │
│  │  & Teams        │  │  (who can access what)      │   │
│  └─────────────────┘  └─────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┼───────────────┐
              │               │               │
              ▼               ▼               ▼
         Dev Server 1    Dev Server 2    Dev Server 3
         (Team Alpha)    (Team Beta)     (Personal)
```

---

## Phase 0 Deliverables

### 0.1 Server Daemon

A service that runs on each dev server:

```rust
// dev_server_daemon/src/main.rs

struct DevServerDaemon {
    config: ServerConfig,
    connection_manager: ConnectionManager,
    mempalace: MemPalaceHost,
    zed_remote: ZedRemoteServer,
}

impl DevServerDaemon {
    async fn run(&mut self) {
        // Start all services
        self.mempalace.start().await;
        self.zed_remote.start().await;

        // Accept client connections
        loop {
            let conn = self.connection_manager.accept().await;
            self.handle_client(conn).await;
        }
    }
}
```

**Responsibilities:**
- Accept and authenticate client connections
- Host Zed remote server (file ops, LSP proxy, terminals)
- Host MemPalace MCP server
- Report health to control plane
- Handle sleep/wake lifecycle

### 0.2 Control Plane API

Manages servers and access:

```
POST   /servers              Create new server
GET    /servers              List user's servers
GET    /servers/:id          Get server details
POST   /servers/:id/start    Wake sleeping server
POST   /servers/:id/stop     Put server to sleep
DELETE /servers/:id          Destroy server

POST   /servers/:id/members  Add team member
DELETE /servers/:id/members/:user_id  Remove member

GET    /servers/:id/connect  Get connection credentials
```

### 0.3 Provisioner

Handles actual infrastructure:

```rust
trait ServerProvisioner {
    async fn create(&self, config: ServerConfig) -> Result<ServerId>;
    async fn destroy(&self, id: ServerId) -> Result<()>;
    async fn start(&self, id: ServerId) -> Result<()>;
    async fn stop(&self, id: ServerId) -> Result<()>;
    async fn snapshot(&self, id: ServerId) -> Result<SnapshotId>;
    async fn restore(&self, snapshot: SnapshotId) -> Result<ServerId>;
}

// Implementations for different backends
struct AwsProvisioner { ... }
struct GcpProvisioner { ... }
struct DockerProvisioner { ... }  // For local dev/testing
```

### 0.4 Base Server Image

Pre-built image with:
- Ubuntu LTS (or similar)
- Dev tools: git, build-essential, curl, etc.
- Language runtimes: Node, Python, Rust, Go
- Dev server daemon (our software)
- MemPalace pre-installed
- Common LSP servers

---

## Phase 0 Milestones

| Milestone | Description | Validation |
|-----------|-------------|------------|
| 0.1 | Docker-based local dev | Can spin up dev server locally |
| 0.2 | Server daemon with Zed remote | Can connect with stock Zed |
| 0.3 | MemPalace integration | MCP accessible from server |
| 0.4 | DO provisioner CLI | Can create/destroy droplets |
| 0.5 | Base image snapshot | Fast provisioning from snapshot |
| 0.6 | Nightly backups | Snapshots to DO Spaces |
| 0.7 | Multi-user auth | Team members can connect |

---

## Decisions

| Question | Decision |
|----------|----------|
| Persistence | Sleep after 2 days idle, nightly backups to DO Spaces |
| Recovery | Defer to later phase |
| Cost model | DO default (hourly billing) |
| Multi-tenancy | One server per team |
| MemPalace seeding | Defer to later phase |

---

## Technology Choices

| Component | Choice | Rationale |
|-----------|--------|-----------|
| Cloud | Digital Ocean | Simple API, predictable pricing |
| Connection | Direct SSH/TCP | Simple, no gateway needed initially |
| Daemon | Rust | Consistency with Zed |
| Protocol | Extend Zed remote | Reuse existing protobuf messages |
| Local dev | Docker | Easy to test locally |
| Auth | SSH keys + tokens | Simple for teams |

---

## Digital Ocean Integration

### Droplet Sizes (Dev Servers)

| Size | vCPUs | RAM | Disk | $/hr | Use Case |
|------|-------|-----|------|------|----------|
| s-1vcpu-2gb | 1 | 2GB | 50GB | $0.018 | Light dev, small projects |
| s-2vcpu-4gb | 2 | 4GB | 80GB | $0.036 | Standard dev work |
| s-4vcpu-8gb | 4 | 8GB | 160GB | $0.071 | Heavy builds, multiple LSPs |
| s-8vcpu-16gb | 8 | 16GB | 320GB | $0.143 | Large monorepos, AI workloads |

### DO API Integration

```rust
// provisioner/src/digital_ocean.rs

use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct DigitalOceanProvisioner {
    client: Client,
    api_token: String,
    ssh_key_ids: Vec<i64>,
    default_region: String,
}

#[derive(Serialize)]
struct CreateDropletRequest {
    name: String,
    region: String,
    size: String,
    image: String,  // Our custom snapshot ID
    ssh_keys: Vec<i64>,
    tags: Vec<String>,
    user_data: String,  // Cloud-init script
}

impl DigitalOceanProvisioner {
    pub async fn create_server(&self, config: ServerConfig) -> Result<ServerId> {
        let user_data = self.generate_cloud_init(&config);

        let request = CreateDropletRequest {
            name: format!("devserver-{}", config.id),
            region: config.region.unwrap_or(self.default_region.clone()),
            size: config.size.to_do_slug(),
            image: self.get_base_image_id(),
            ssh_keys: self.ssh_key_ids.clone(),
            tags: vec!["devserver".into(), config.team_id.clone()],
            user_data,
        };

        let response = self.client
            .post("https://api.digitalocean.com/v2/droplets")
            .bearer_auth(&self.api_token)
            .json(&request)
            .send()
            .await?;

        // ... handle response
    }

    pub async fn snapshot_server(&self, id: ServerId) -> Result<SnapshotId> {
        // Power off, snapshot, power on
    }

    pub async fn destroy_server(&self, id: ServerId) -> Result<()> {
        self.client
            .delete(format!("https://api.digitalocean.com/v2/droplets/{}", id))
            .bearer_auth(&self.api_token)
            .send()
            .await?;
        Ok(())
    }
}
```

### Cloud-Init Bootstrap Script

```yaml
#cloud-config
package_update: true
packages:
  - docker.io
  - git
  - build-essential
  - curl

write_files:
  - path: /etc/systemd/system/devserver.service
    content: |
      [Unit]
      Description=Dev Server Daemon
      After=network.target

      [Service]
      Type=simple
      User=dev
      ExecStart=/opt/devserver/daemon
      Restart=always
      Environment=MEMPALACE_DB=/data/mempalace

      [Install]
      WantedBy=multi-user.target

runcmd:
  - useradd -m -s /bin/bash dev
  - mkdir -p /opt/devserver /data/mempalace
  - curl -fsSL https://your-cdn.com/daemon-linux-amd64 -o /opt/devserver/daemon
  - chmod +x /opt/devserver/daemon
  - systemctl enable devserver
  - systemctl start devserver
```

### Cost Model

Follow DO default hourly billing. Nightly backups to DO Spaces for persistence.

---

## Protocol: Extend Zed Remote

**Approach:** Use Zed's existing SSH-based remote protocol, fork `HeadlessProject` to add:
- MCP hosting for MemPalace
- Team presence (cursors, users)
- Activity tracking

### Forked Server Structure

```rust
pub struct DevServerProject {
    // Keep from HeadlessProject
    worktrees: HashMap<WorktreeId, Entity<Worktree>>,
    language_servers: HashMap<LanguageServerId, LanguageServer>,
    buffers: HashMap<BufferId, Entity<Buffer>>,

    // Add
    mcp_host: McpHost,           // Hosts MemPalace
    team_presence: TeamPresence, // Track connected users
}
```

---

## Next Steps

See `phase-0-punchlist.md` for detailed action items.

1. **Local setup**: DO CLI, SSH keys, Rust toolchain
2. **Manual test**: Create droplet, install Zed remote, connect
3. **Daemon**: Build server daemon with MCP hosting
4. **Provisioner**: CLI to automate droplet management
5. **Base image**: Snapshot for fast provisioning
6. **Team auth**: Multi-user connection support

