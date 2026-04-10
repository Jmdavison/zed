#!/bin/bash
set -euo pipefail

# Push Dev Server Image to Docker Hub
#
# Prerequisites:
#   - Docker installed and running
#   - Logged into Docker Hub: docker login
#
# Configuration (via environment or .env file):
#   DOCKERHUB_USERNAME - Your Docker Hub username
#   IMAGE_TAG          - Tag for the image (default: latest)
#
# Usage:
#   export DOCKERHUB_USERNAME=yourusername
#   ./push-to-dockerhub.sh
#
#   Or with .env file:
#   echo "DOCKERHUB_USERNAME=yourusername" > .env
#   ./push-to-dockerhub.sh

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
ENV_FILE="$SCRIPT_DIR/.env"

# Load .env if exists
if [ -f "$ENV_FILE" ]; then
    export $(grep -v '^#' "$ENV_FILE" | xargs)
fi

# Configuration
DOCKERHUB_USERNAME="${DOCKERHUB_USERNAME:-}"
IMAGE_NAME="devserver"
IMAGE_TAG="${IMAGE_TAG:-latest}"
BUILD_TAG="${BUILD_TAG:-$(date +%Y%m%d)}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

# Validate
if [ -z "$DOCKERHUB_USERNAME" ]; then
    log_error "DOCKERHUB_USERNAME is not set"
    echo ""
    echo "Set it via environment variable:"
    echo "  export DOCKERHUB_USERNAME=yourusername"
    echo ""
    echo "Or create $ENV_FILE:"
    echo "  echo 'DOCKERHUB_USERNAME=yourusername' > $ENV_FILE"
    exit 1
fi

FULL_IMAGE="$DOCKERHUB_USERNAME/$IMAGE_NAME"

log_info "Building and pushing to: $FULL_IMAGE"

# Check Docker login
if ! docker info 2>/dev/null | grep -q "Username"; then
    log_warn "Not logged into Docker Hub. Running docker login..."
    docker login
fi

# Build
log_info "Building image..."
cd "$REPO_ROOT"

docker build \
    -f explore/docker/Dockerfile.devserver \
    -t "$FULL_IMAGE:$IMAGE_TAG" \
    -t "$FULL_IMAGE:$BUILD_TAG" \
    .

# Push
log_info "Pushing $FULL_IMAGE:$IMAGE_TAG..."
docker push "$FULL_IMAGE:$IMAGE_TAG"

log_info "Pushing $FULL_IMAGE:$BUILD_TAG..."
docker push "$FULL_IMAGE:$BUILD_TAG"

# Summary
echo ""
log_info "Successfully pushed:"
echo "  - $FULL_IMAGE:$IMAGE_TAG"
echo "  - $FULL_IMAGE:$BUILD_TAG"
echo ""
echo "To pull on a droplet:"
echo "  docker pull $FULL_IMAGE:$IMAGE_TAG"
echo ""
echo "To run:"
echo "  docker run -d --name devserver \\"
echo "    -p 22:22 \\"
echo "    -e SSH_PUBLIC_KEY=\"\$(cat ~/.ssh/id_ed25519.pub)\" \\"
echo "    -e START_DAEMON=1 \\"
echo "    -v devserver-data:/home/dev \\"
echo "    $FULL_IMAGE:$IMAGE_TAG"
