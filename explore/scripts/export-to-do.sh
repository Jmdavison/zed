#!/bin/bash
set -euo pipefail

# Export Dev Server Docker Image to Digital Ocean Custom Image
#
# Prerequisites:
#   - doctl CLI installed and authenticated
#   - Docker installed and running
#   - DO Spaces bucket created for image storage
#
# Usage:
#   ./export-to-do.sh [options]
#
# Options:
#   --region REGION     DO region (default: nyc1)
#   --spaces-bucket     DO Spaces bucket name (required)
#   --image-name        Name for the custom image (default: devserver-base)
#   --skip-build        Skip Docker build, use existing image

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
DOCKER_IMAGE="devserver-base"
IMAGE_NAME="devserver-base"
REGION="nyc1"
SPACES_BUCKET=""
SKIP_BUILD=false
TIMESTAMP=$(date +%Y%m%d-%H%M%S)

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }
log_step() { echo -e "${BLUE}[STEP]${NC} $1"; }

usage() {
    cat << EOF
Usage: $0 [options]

Export Dev Server Docker image to Digital Ocean as a custom image.

Options:
  --region REGION       DO region (default: nyc1)
  --spaces-bucket NAME  DO Spaces bucket name (required)
  --image-name NAME     Name for the custom image (default: devserver-base)
  --skip-build          Skip Docker build, use existing image
  -h, --help            Show this help message

Example:
  $0 --spaces-bucket my-images-bucket --region nyc1
EOF
    exit 1
}

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --region)
            REGION="$2"
            shift 2
            ;;
        --spaces-bucket)
            SPACES_BUCKET="$2"
            shift 2
            ;;
        --image-name)
            IMAGE_NAME="$2"
            shift 2
            ;;
        --skip-build)
            SKIP_BUILD=true
            shift
            ;;
        -h|--help)
            usage
            ;;
        *)
            log_error "Unknown option: $1"
            usage
            ;;
    esac
done

# Validate required arguments
if [ -z "$SPACES_BUCKET" ]; then
    log_error "Missing required argument: --spaces-bucket"
    usage
fi

# Check prerequisites
check_prerequisites() {
    log_step "Checking prerequisites..."

    if ! command -v docker &> /dev/null; then
        log_error "Docker is not installed"
        exit 1
    fi

    if ! docker info &> /dev/null; then
        log_error "Docker daemon is not running"
        exit 1
    fi

    if ! command -v doctl &> /dev/null; then
        log_error "doctl CLI is not installed"
        exit 1
    fi

    if ! doctl account get &> /dev/null; then
        log_error "doctl is not authenticated. Run: doctl auth init"
        exit 1
    fi

    log_info "All prerequisites satisfied"
}

# Build Docker image
build_image() {
    if [ "$SKIP_BUILD" = true ]; then
        log_info "Skipping Docker build (--skip-build)"
        return
    fi

    log_step "Building Docker image..."
    cd "$REPO_ROOT"

    docker build \
        -f explore/docker/Dockerfile.devserver \
        -t "$DOCKER_IMAGE:latest" \
        -t "$DOCKER_IMAGE:$TIMESTAMP" \
        .

    log_info "Docker image built: $DOCKER_IMAGE:latest"
}

# Export image filesystem
export_filesystem() {
    log_step "Exporting filesystem from Docker image..."

    EXPORT_DIR=$(mktemp -d)
    TARBALL="$EXPORT_DIR/devserver-$TIMESTAMP.tar.gz"

    # Create container without starting it
    CONTAINER_ID=$(docker create "$DOCKER_IMAGE:latest")
    log_info "Created container: $CONTAINER_ID"

    # Export filesystem
    docker export "$CONTAINER_ID" | gzip > "$TARBALL"
    log_info "Exported to: $TARBALL"

    # Cleanup container
    docker rm "$CONTAINER_ID" > /dev/null

    # Get file size
    SIZE=$(du -h "$TARBALL" | cut -f1)
    log_info "Tarball size: $SIZE"

    echo "$TARBALL"
}

# Upload to DO Spaces
upload_to_spaces() {
    local tarball="$1"
    local filename=$(basename "$tarball")

    log_step "Uploading to DO Spaces..."

    # Upload using doctl (requires spaces access configured)
    # Note: doctl doesn't have native Spaces support, using s3cmd or aws cli
    # For now, provide instructions

    log_warn "Automated Spaces upload not implemented yet."
    log_info "Please upload manually:"
    echo ""
    echo "  Option 1: Using s3cmd"
    echo "    s3cmd put $tarball s3://$SPACES_BUCKET/$filename"
    echo ""
    echo "  Option 2: Using AWS CLI (with DO Spaces endpoint)"
    echo "    aws s3 cp $tarball s3://$SPACES_BUCKET/$filename \\"
    echo "      --endpoint-url https://${REGION}.digitaloceanspaces.com"
    echo ""
    echo "  Option 3: DO Console"
    echo "    Upload via https://cloud.digitalocean.com/spaces"
    echo ""

    # Return the expected Spaces URL
    echo "https://${SPACES_BUCKET}.${REGION}.digitaloceanspaces.com/$filename"
}

# Create custom image from uploaded tarball
create_custom_image() {
    local spaces_url="$1"

    log_step "Creating DO custom image..."

    # Note: DO custom images require raw disk format, not Docker export
    # This is a limitation - Docker exports are layered filesystems

    log_warn "Direct Docker-to-DO-image conversion has limitations."
    log_info "Recommended approach for production:"
    echo ""
    echo "  1. Create a droplet from Ubuntu 24.04"
    echo "  2. Run setup script (derived from Dockerfile)"
    echo "  3. Snapshot the droplet"
    echo ""
    echo "  Alternative: Use Packer with DO builder"
    echo "    packer build devserver.pkr.hcl"
    echo ""

    # For reference, the doctl command would be:
    echo "  If you have a raw disk image:"
    echo "    doctl compute image create $IMAGE_NAME \\"
    echo "      --region $REGION \\"
    echo "      --image-url $spaces_url \\"
    echo "      --image-distribution Ubuntu"
}

# Generate setup script (alternative to Docker export)
generate_setup_script() {
    log_step "Generating VM setup script..."

    SETUP_SCRIPT="$REPO_ROOT/explore/scripts/setup-devserver-vm.sh"

    cat > "$SETUP_SCRIPT" << 'SETUP_EOF'
#!/bin/bash
set -euo pipefail

# Dev Server VM Setup Script
# Run this on a fresh Ubuntu 24.04 droplet, then snapshot it
#
# Usage: curl -sSL <url> | sudo bash

export DEBIAN_FRONTEND=noninteractive

echo "=== Installing base packages ==="
apt-get update
apt-get install -y --no-install-recommends \
    build-essential git curl wget ca-certificates gnupg \
    libssl3 libcurl4-openssl-dev libgit2-1.7 libsqlite3-0 \
    libzstd1 zstd htop procps openssh-server netcat-openbsd \
    vim-tiny jq unzip

echo "=== Installing Node.js 22 ==="
curl -fsSL https://deb.nodesource.com/setup_22.x | bash -
apt-get install -y nodejs
npm install -g typescript typescript-language-server \
    vscode-langservers-extracted @tailwindcss/language-server yaml-language-server

echo "=== Installing Python 3.12 ==="
apt-get install -y python3.12 python3.12-venv python3-pip
update-alternatives --install /usr/bin/python3 python3 /usr/bin/python3.12 1

echo "=== Installing Go 1.22 ==="
curl -fsSL https://go.dev/dl/go1.22.5.linux-amd64.tar.gz | tar -C /usr/local -xzf -
export PATH="/usr/local/go/bin:$PATH"
/usr/local/go/bin/go install golang.org/x/tools/gopls@latest

echo "=== Installing MemPalace ==="
python3 -m venv /opt/mempalace
/opt/mempalace/bin/pip install --upgrade pip
/opt/mempalace/bin/pip install mempalace
ln -sf /opt/mempalace/bin/mempalace /usr/local/bin/mempalace

echo "=== Creating dev user ==="
useradd -m -s /bin/bash -G sudo dev || true
echo 'dev ALL=(ALL) NOPASSWD:ALL' >> /etc/sudoers

echo "=== Installing Rust for dev user ==="
su - dev -c 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y'
su - dev -c 'source $HOME/.cargo/env && rustup component add rust-analyzer'
su - dev -c 'echo "source \$HOME/.cargo/env" >> ~/.bashrc'
su - dev -c 'echo "export PATH=/usr/local/go/bin:\$HOME/go/bin:\$PATH" >> ~/.bashrc'
su - dev -c 'mkdir -p ~/projects ~/.config/zed'

echo "=== Setting up directories ==="
mkdir -p /opt/devserver
chown dev:dev /opt/devserver

echo "=== Setup complete ==="
echo "Next steps:"
echo "  1. Upload daemon binary to /opt/devserver/daemon"
echo "  2. Copy devserver.service to /etc/systemd/system/"
echo "  3. Run: systemctl enable devserver && systemctl start devserver"
echo "  4. Snapshot this droplet"
SETUP_EOF

    chmod +x "$SETUP_SCRIPT"
    log_info "Setup script created: $SETUP_SCRIPT"
}

# Main
main() {
    echo ""
    echo "======================================"
    echo "  Dev Server Image Export"
    echo "======================================"
    echo ""

    check_prerequisites
    build_image

    # Export filesystem
    TARBALL=$(export_filesystem)

    # Upload instructions
    SPACES_URL=$(upload_to_spaces "$TARBALL")

    # Custom image instructions
    create_custom_image "$SPACES_URL"

    # Generate alternative setup script
    generate_setup_script

    echo ""
    echo "======================================"
    echo "  Summary"
    echo "======================================"
    echo ""
    echo "  Docker image: $DOCKER_IMAGE:latest"
    echo "  Tarball: $TARBALL"
    echo "  Setup script: explore/scripts/setup-devserver-vm.sh"
    echo ""
    echo "  Recommended next step:"
    echo "    1. Create Ubuntu 24.04 droplet"
    echo "    2. Run: curl -sSL <your-url>/setup-devserver-vm.sh | sudo bash"
    echo "    3. Snapshot the droplet via DO console"
    echo ""
}

main "$@"
