#!/bin/bash
set -e

echo "=== DevServer Startup ==="

# Add SSH public keys if provided via environment variable
if [ -n "$SSH_PUBLIC_KEY" ]; then
    echo "Adding SSH public key..."
    echo "$SSH_PUBLIC_KEY" >> /home/dev/.ssh/authorized_keys
    chmod 600 /home/dev/.ssh/authorized_keys
    chown dev:dev /home/dev/.ssh/authorized_keys
fi

# Add SSH public keys from file if mounted
if [ -f /config/authorized_keys ]; then
    echo "Adding SSH keys from /config/authorized_keys..."
    cat /config/authorized_keys >> /home/dev/.ssh/authorized_keys
    chmod 600 /home/dev/.ssh/authorized_keys
    chown dev:dev /home/dev/.ssh/authorized_keys
fi

# Start SSH server
echo "Starting SSH server..."
/usr/sbin/sshd

# Initialize MemPalace database if needed
if [ ! -d "$MEMPALACE_DB" ] || [ -z "$(ls -A $MEMPALACE_DB 2>/dev/null)" ]; then
    echo "Initializing MemPalace database at $MEMPALACE_DB..."
    mkdir -p "$MEMPALACE_DB"
    chown dev:dev "$MEMPALACE_DB"
    # Initialize mempalace here when available
    # su - dev -c "mempalace init --db $MEMPALACE_DB"
fi

# Start the daemon
echo "Starting devserver daemon on port $DEVSERVER_PORT..."
exec /opt/devserver/daemon run \
    --port "$DEVSERVER_PORT" \
    --mempalace-db "$MEMPALACE_DB" \
    --idle-timeout-hours "${IDLE_TIMEOUT_HOURS:-48}" \
    ${TEST_MODE:+--test-mode}
