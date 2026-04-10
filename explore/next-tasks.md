# Next Tasks

## 1. Daemon Binary
Single Rust binary that runs on droplet:
- Wraps Zed's `remote_server` crate
- Hosts MemPalace MCP over the connection
- Accepts multiple client connections
- Tracks activity for auto-sleep

**Input:** SSH connection from client
**Output:** Zed remote protocol + MCP messages

## 2. Provisioner CLI
Rust CLI tool for droplet management:
- `create` - Spin up droplet, run cloud-init, return IP
- `destroy` - Terminate droplet
- `list` - Show active droplets
- `ssh` - Quick connect helper

**Wraps:** DO API via `reqwest`

## 3. Base Image ✅ DONE

Pre-baked DO snapshot:
- Ubuntu 24.04 + dev tools
- Daemon binary at `/opt/devserver/daemon`
- MemPalace pre-installed
- Systemd service configured

**Result:** 30-second provisioning instead of 5+ minutes

**Implementation:**
```
explore/docker/
├── Dockerfile.devserver    # Multi-stage build (builder + runtime)
├── devserver.service       # Systemd unit file
├── entrypoint.sh           # Docker testing entrypoint
├── docker-compose.yml      # For droplet deployment
└── cloud-init.yaml         # Cloud-init for new droplets

explore/scripts/
├── push-to-dockerhub.sh    # Build and push to Docker Hub
├── export-to-do.sh         # Export image to DO
└── setup-devserver-vm.sh   # Generated: run on fresh droplet
```

**Docker Hub Workflow:**
```bash
# 1. Configure your Docker Hub username
export DOCKERHUB_USERNAME=yourusername
# Or create: explore/scripts/.env with DOCKERHUB_USERNAME=yourusername

# 2. Build and push to Docker Hub
./explore/scripts/push-to-dockerhub.sh

# 3. Image is now available at:
#    docker.io/yourusername/devserver:latest
```

**Local Testing:**
```bash
# Build locally
docker build -f explore/docker/Dockerfile.devserver -t devserver-base .

# Run locally
docker run -it --rm -p 2222:22 \
  -e SSH_PUBLIC_KEY="$(cat ~/.ssh/id_ed25519.pub)" \
  -e START_DAEMON=1 \
  devserver-base

# SSH in
ssh dev@localhost -p 2222
```

**Included tools:**
- Node.js 22 + npm + TypeScript LSP
- Python 3.12 + pyright
- Rust + rust-analyzer
- Go 1.22 + gopls
- MemPalace at `/opt/mempalace`

## 4. Cloud-Init Script ✅ DONE

Bootstrap script for fresh droplets:
- Installs Docker
- Pulls image from Docker Hub
- Starts container via docker-compose
- Sets up helper scripts

**File:** `explore/docker/cloud-init.yaml`

**How it works:**
1. Provisioner CLI substitutes variables (DOCKERHUB_USERNAME, SSH_PUBLIC_KEY)
2. Passes cloud-init to DO API when creating droplet
3. Droplet boots, installs Docker, pulls image, starts container
4. ~2-3 min to fully ready (vs 5-10 min building from scratch)

**Helper scripts installed on droplet:**
- `devserver-status` - Show container status
- `devserver-logs` - Follow container logs
- `devserver-update` - Pull latest image and restart

## 5. Team Auth
Simple token-based auth:
- Server generates invite tokens
- Clients connect with token
- Map tokens to user IDs for presence
