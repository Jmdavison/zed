# =============================================================================
# Dev Server Docker Image
# =============================================================================
#
# Build from explore/ directory:
#   docker build -f docker/Dockerfile -t devserver .
#
# Or from repo root:
#   docker build -f explore/docker/Dockerfile -t devserver explore/
#
# =============================================================================
# Stage 1: Build the daemon binary
# =============================================================================
FROM rust:1.85-bookworm AS builder

WORKDIR /build

# Copy source from daemon directory (build context is explore/)
COPY daemon/Cargo.toml daemon/Cargo.lock ./
COPY daemon/src/ src/

# Build release binary
RUN cargo build --release

# =============================================================================
# Stage 2: Create the base dev server image
# =============================================================================
FROM ubuntu:24.04

# Prevent interactive prompts during package installation
ENV DEBIAN_FRONTEND=noninteractive

# Install base development tools
RUN apt-get update && apt-get install -y --no-install-recommends \
    # Essential build tools
    build-essential \
    pkg-config \
    cmake \
    git \
    curl \
    wget \
    ca-certificates \
    gnupg \
    sudo \
    # SSH server for remote access
    openssh-server \
    # Useful utilities
    htop \
    tmux \
    vim \
    jq \
    unzip \
    # Python (for MemPalace and general dev)
    python3 \
    python3-pip \
    python3-venv \
    # Node.js prerequisites
    && mkdir -p /etc/apt/keyrings \
    && curl -fsSL https://deb.nodesource.com/gpgkey/nodesource-repo.gpg.key | gpg --dearmor -o /etc/apt/keyrings/nodesource.gpg \
    && echo "deb [signed-by=/etc/apt/keyrings/nodesource.gpg] https://deb.nodesource.com/node_22.x nodistro main" > /etc/apt/sources.list.d/nodesource.list \
    && apt-get update \
    && apt-get install -y nodejs \
    # Clean up
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

# Install Rust (for the dev user, not root)
ENV RUSTUP_HOME=/opt/rust
ENV CARGO_HOME=/opt/rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --no-modify-path
ENV PATH="/opt/rust/bin:${PATH}"

# Install common LSP servers
RUN npm install -g \
    typescript \
    typescript-language-server \
    vscode-langservers-extracted \
    yaml-language-server \
    @tailwindcss/language-server

# Install Python tools and MemPalace
RUN pip3 install --break-system-packages \
    python-lsp-server \
    ruff \
    ruff-lsp \
    mempalace

# Create dev user
RUN useradd -m -s /bin/bash -G sudo dev \
    && echo "dev ALL=(ALL) NOPASSWD:ALL" >> /etc/sudoers

# Create directories
RUN mkdir -p /opt/devserver /data/mempalace /data/projects \
    && chown -R dev:dev /data

# Copy the daemon binary from builder stage
COPY --from=builder /build/target/release/devserver-daemon /opt/devserver/daemon
RUN chmod +x /opt/devserver/daemon

# Copy startup script
COPY docker/entrypoint.sh /opt/devserver/entrypoint.sh
RUN chmod +x /opt/devserver/entrypoint.sh

# Configure SSH
RUN mkdir /var/run/sshd \
    && sed -i 's/#PermitRootLogin prohibit-password/PermitRootLogin no/' /etc/ssh/sshd_config \
    && sed -i 's/#PasswordAuthentication yes/PasswordAuthentication no/' /etc/ssh/sshd_config \
    && sed -i 's/#PubkeyAuthentication yes/PubkeyAuthentication yes/' /etc/ssh/sshd_config

# Create SSH directory for dev user
RUN mkdir -p /home/dev/.ssh \
    && chmod 700 /home/dev/.ssh \
    && chown dev:dev /home/dev/.ssh

# Environment variables
ENV MEMPALACE_DB=/data/mempalace
ENV DEVSERVER_PORT=2222

# Expose ports
# 22 - SSH
# 2222 - Daemon (Zed remote + MCP)
EXPOSE 22 2222

# Health check
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -sf http://localhost:2222/health || exit 1

WORKDIR /data/projects

ENTRYPOINT ["/opt/devserver/entrypoint.sh"]
