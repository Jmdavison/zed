# Phase 0 Punchlist

Practical steps to build the shared dev server infrastructure.

## Decisions Summary

| Decision | Answer |
|----------|--------|
| Hosting | Dedicated DO droplet per team |
| Networking | Direct connection (public IP) |
| Sleep timeout | 2 days |
| Backups | Nightly to DO Spaces |
| Recovery | Defer to later phase |
| Cost model | DO default (hourly) |
| Multi-tenancy | One server per team |
| MemPalace seeding | Defer to later phase |

---

## Local Dev Setup

### 1. Digital Ocean

```bash
# Install doctl CLI
brew install doctl

# Authenticate (requires API token from DO dashboard)
doctl auth init

# Verify
doctl account get

# Create SSH key for server access
ssh-keygen -t ed25519 -f ~/.ssh/devserver -C "devserver"

# Add to DO
doctl compute ssh-key create devserver --public-key "$(cat ~/.ssh/devserver.pub)"

# Note the key ID for later
doctl compute ssh-key list
```

**DO Dashboard Setup:**
- [ ] Create DO account if needed
- [ ] Generate API token: https://cloud.digitalocean.com/account/api/tokens
- [ ] Create a project for dev servers
- [ ] Set up billing alerts

### 2. Rust Toolchain

```bash
# Ensure latest stable
rustup update stable

# Add Linux cross-compilation target (for building server binary on Mac)
rustup target add x86_64-unknown-linux-gnu

# Install cross for easier cross-compilation
cargo install cross
```

### 3. Project Setup

```bash
# Create new workspace outside Zed repo
mkdir -p ~/repos/devserver-platform
cd ~/repos/devserver-platform

# Initialize workspace
cargo init --name devserver-platform
```

### 4. MemPalace

```bash
# Install MemPalace locally to understand it
pip install mempalace

# Test MCP server locally
mempalace mcp
```

### 5. Environment Variables

```bash
# Add to ~/.zshrc or ~/.bashrc
export DO_API_TOKEN="your-token-here"
export DO_SSH_KEY_ID="your-key-id"
export DO_REGION="nyc1"  # or your preferred region
```

---

## Build Steps

### Step 1: Server Daemon (Local Docker)

**Goal:** Run Zed remote server + MemPalace in Docker locally

```
[ ] Create Dockerfile with Ubuntu base
[ ] Install Zed remote server binary
[ ] Install MemPalace
[ ] Create daemon wrapper that starts both
[ ] Test: connect stock Zed to container
```

### Step 2: Server Daemon (Binary)

**Goal:** Single binary that runs on DO droplet

```
[ ] Create dev_server crate
[ ] Fork/adapt HeadlessProject from Zed
[ ] Add MCP hosting for MemPalace
[ ] Add connection manager (SSH-based initially)
[ ] Cross-compile for Linux
[ ] Test on DO droplet manually
```

### Step 3: Provisioner CLI

**Goal:** CLI tool to create/destroy DO droplets

```
[ ] Create provisioner crate
[ ] Implement DO API client (create, destroy, list)
[ ] Add cloud-init script generation
[ ] Upload daemon binary on create
[ ] Test: create droplet, SSH in, verify daemon running
```

### Step 4: Base Image

**Goal:** Pre-baked DO snapshot for fast provisioning

```
[ ] Create droplet with all dependencies
[ ] Install: git, build-essential, rust, node, python, go
[ ] Install: common LSP servers
[ ] Install: MemPalace
[ ] Pre-install daemon binary
[ ] Create DO snapshot
[ ] Update provisioner to use snapshot
```

### Step 5: Nightly Backups

**Goal:** Automated snapshots to DO Spaces

```
[ ] Create DO Spaces bucket
[ ] Add cron job to daemon for nightly snapshot trigger
[ ] Implement snapshot upload to Spaces
[ ] Test restore from snapshot
```

### Step 6: Team Auth

**Goal:** Multiple users can connect to same server

```
[ ] Add user registry to daemon
[ ] Implement token-based auth (JWT or simple)
[ ] Add team invite flow
[ ] Test: 2 users connect simultaneously
```

---

## Validation Checkpoints

| Checkpoint | Test |
|------------|------|
| Docker works | `docker run devserver` → Zed can connect |
| DO works | `./provisioner create` → droplet running |
| Daemon works | SSH to droplet → daemon responding |
| MemPalace works | Claude MCP connected → can query memory |
| Multi-user works | 2 Zed clients connected → see each other's cursors |
| Backup works | Snapshot created → can restore |

---

## File Structure

```
devserver-platform/
├── Cargo.toml              # Workspace root
├── crates/
│   ├── daemon/             # Server daemon binary
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── connection.rs
│   │       ├── mcp_host.rs
│   │       └── project.rs  # Forked from HeadlessProject
│   │
│   ├── provisioner/        # CLI for DO management
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── digital_ocean.rs
│   │       └── cloud_init.rs
│   │
│   └── protocol/           # Shared types
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs
│
├── docker/
│   └── Dockerfile          # Local dev image
│
└── scripts/
    ├── build-linux.sh      # Cross-compile daemon
    └── create-base-image.sh
```

---

## Commands Reference

```bash
# Local dev
docker build -t devserver ./docker
docker run -p 2222:22 devserver

# Provisioner (once built)
./provisioner create --team myteam --size s-2vcpu-4gb
./provisioner list
./provisioner destroy <id>
./provisioner ssh <id>

# Cross-compile daemon
cross build --target x86_64-unknown-linux-gnu --release -p daemon

# Deploy daemon to existing droplet
scp target/x86_64-unknown-linux-gnu/release/daemon root@<ip>:/opt/devserver/
ssh root@<ip> "systemctl restart devserver"
```

---

## Dependencies to Add

```toml
# daemon/Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
tokio-tungstenite = "0.21"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = "0.3"

# For Zed remote protocol
prost = "0.12"

# provisioner/Cargo.toml
[dependencies]
reqwest = { version = "0.11", features = ["json"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
clap = { version = "4", features = ["derive"] }
anyhow = "1"
```

---

## First Session Goals

1. [ ] DO account set up and authed locally
2. [ ] Create test droplet manually via `doctl`
3. [ ] SSH into droplet, install Zed remote server
4. [ ] Connect stock Zed to droplet
5. [ ] Install MemPalace on droplet
6. [ ] Verify MCP server accessible

Once this works manually, automate it.
