# Server Picker

A GPUI-based modal for selecting and managing dev server connections in the thin client.

## Overview

The Server Picker replaces Zed's default launch behavior. Instead of opening an empty window or recent projects, it shows a list of configured dev servers that users can connect to.

## Files

- `src/config.rs` - Standalone configuration file handling (`~/.config/devserver/servers.json`)
- `src/server_picker.rs` - GPUI modal component (requires Zed dependencies)

## Configuration File Format

The servers are stored in `~/.config/devserver/servers.json`:

```json
{
  "servers": [
    {
      "id": "uuid-here",
      "name": "Production Server",
      "host": "prod.example.com",
      "port": 22,
      "username": "dev",
      "last_connected": "2024-01-15T10:30:00Z",
      "default_path": "/home/dev/project"
    },
    {
      "id": "another-uuid",
      "name": "Staging Server",
      "host": "staging.example.com",
      "username": "admin",
      "last_connected": null,
      "default_path": null
    }
  ]
}
```

## Integration into Stripped Zed

### Step 1: Add to Workspace

Copy this crate to `crates/server_picker/` and add to `Cargo.toml`:

```toml
[workspace]
members = [
    # ... other crates
    "crates/server_picker",
]

[workspace.dependencies]
server_picker = { path = "crates/server_picker" }
```

### Step 2: Update Cargo.toml

Replace the placeholder dependencies with real paths:

```toml
[dependencies]
anyhow = "1.0"
chrono = { version = "0.4", features = ["serde"] }
dirs = "4.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.1.2", features = ["v4"] }

# Zed crates
gpui.workspace = true
ui.workspace = true
picker.workspace = true
editor.workspace = true
menu.workspace = true
remote.workspace = true
workspace.workspace = true
settings.workspace = true
util.workspace = true
recent_projects.workspace = true
zed_actions.workspace = true
```

### Step 3: Initialize in main.rs

In the stripped `crates/zed/src/main.rs`:

```rust
use server_picker::{self, ServerPicker};

fn main() {
    // ... existing initialization ...

    app.run(|cx| {
        // Initialize server picker
        server_picker::init(cx);

        // On launch, show server picker instead of empty window
        cx.spawn(|cx| async move {
            cx.update(|cx| {
                // Open server picker modal on launch
                let app_state = // ... get app state ...;
                cx.open_window(
                    gpui::WindowOptions::default(),
                    |window, cx| {
                        let workspace = cx.new(|cx| {
                            workspace::Workspace::new(None, None, app_state.clone(), window, cx)
                        });

                        workspace.update(cx, |workspace, cx| {
                            server_picker::open_server_picker(app_state, window, cx);
                        });

                        workspace
                    },
                );
            })
        })
        .detach();
    });
}
```

### Step 4: Replace Launch Flow

In the workspace initialization, hook into the remote connection flow:

```rust
// In workspace/src/workspace.rs, add handler for server selection
fn on_server_selected(
    connection_options: RemoteConnectionOptions,
    paths: Vec<PathBuf>,
    app_state: Arc<AppState>,
    cx: &mut AsyncApp,
) {
    recent_projects::open_remote_project(
        connection_options,
        paths,
        app_state,
        OpenOptions::default(),
        cx,
    )
    .await;
}
```

## Features

### Server List View
- Shows all configured servers sorted by last connection time
- Click to connect, or use keyboard navigation (Up/Down + Enter)
- Delete button to remove servers

### Add Server Form
- Name (display name)
- Host (hostname or IP)
- Username (optional, defaults to current user)
- Port (optional, defaults to 22)

### Keyboard Shortcuts
- `Enter` - Connect to selected server
- `Escape` - Close modal / cancel add form
- `Up/Down` - Navigate server list

## Testing the Config Module Standalone

The config module can be tested without Zed dependencies:

```bash
cd explore/crates/server_picker
cargo test
```

## Future Enhancements

1. **SSH Key Selection** - Allow selecting which SSH key to use
2. **Connection Status** - Show if server is reachable before connecting
3. **Server Groups** - Organize servers by team/project
4. **Import from SSH Config** - Parse `~/.ssh/config` for existing hosts
5. **MCP Proxy Status** - Show MemPalace connection status per server
