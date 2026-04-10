# Phase 1: Thin Client

## Core Features (Post-Strip)

1. **Server Picker** - Launch shows server list, not empty window
2. **Unified MCP Hub** - Local MCP server that aggregates tools for agents
3. **Rebrand** - Name, icon, remove Zed account

---

## Step 1: Strip & Build ✅ PLANNED

**Documentation:** `explore/strip-plan.md`

The strip plan categorizes ~200 Zed crates:
- **KEEP (~105-115 crates):** GPUI, editor, language/LSP, remote, workspace
- **REMOVE (~85+ crates):** AI/agent, collab, extensions, telemetry

Includes:
- Detailed crate categorization
- Bash script for automated stripping
- Post-strip task list (Cargo.toml updates, import fixes)
- Validation checklist

**Next:** Execute strip script on fresh Zed clone, fix compilation errors.

---

## Step 2: Server Picker ✅ IMPLEMENTED

**Location:** `explore/crates/server_picker/`

Components:
- `src/config.rs` - Config file handling (compiles, tests pass)
- `src/picker_ui.rs.template` - GPUI modal template
- `README.md` - Integration guide
- `Cargo.toml` - Package config

**Config File:** `~/.config/devserver/servers.json`
```json
{
  "servers": [
    {
      "id": "uuid",
      "name": "My Server",
      "host": "example.com",
      "port": 22,
      "username": "dev",
      "last_connected": "2024-01-15T10:30:00Z",
      "default_path": "/home/dev/project"
    }
  ]
}
```

**Features:**
- Server list sorted by last connection
- Add/remove servers via UI
- Connects via Zed's existing remote flow (SshConnectionOptions)
- Keyboard navigation (Up/Down/Enter/Escape)

**Next:** Integrate into stripped Zed codebase.

---

## Step 3: Unified MCP Hub ✅ IMPLEMENTED

**Location:** `explore/crates/devserver_mcp/`

A local MCP server that provides a unified API for agents, abstracting remote server connections.

### Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                         Local Machine                                │
│                                                                      │
│   Claude/Agent ────► devserver-mcp (local hub)                      │
│                              │                                       │
│                              ├── Memory Tools ──► MemPalace (remote)│
│                              ├── Server Tools ──► Server management │
│                              └── Shell Tools ───► Remote execution  │
│                                                                      │
│   Thin Client ─────────────────────────────────► Remote Dev Server  │
│   (updates ~/.config/devserver/servers.json)                        │
└─────────────────────────────────────────────────────────────────────┘
```

### Tools Provided

| Category | Tool | Description |
|----------|------|-------------|
| **Memory** | `memory_store` | Store knowledge in shared MemPalace |
| | `memory_recall` | Recall memory by ID |
| | `memory_search` | Search memories by query |
| | `memory_forget` | Remove a memory |
| **Server** | `server_list` | List configured servers |
| | `server_current` | Get current server info |
| | `server_status` | Check connection health |
| **Shell** | `shell_run` | Execute command on remote server |

### Usage

```bash
# Build
cd explore && cargo build -p devserver-mcp --release

# Install
cp target/release/devserver-mcp /usr/local/bin/

# Configure Claude (one-time)
claude mcp add devserver -- devserver-mcp
```

### Benefits Over Direct Proxy

| Feature | mcp-proxy (old) | devserver-mcp (new) |
|---------|-----------------|---------------------|
| MemPalace | Forward only | ✅ Full integration |
| Server mgmt | ❌ | ✅ List, status |
| Shell access | ❌ | ✅ Programmatic |
| Extensible | ❌ | ✅ Add more tools |
| Single config | ❌ | ✅ One MCP for agents |

**Next:** Add more tools as needed (git integration, project context, etc.)

---

## Step 4: Rebrand

- App name/icon
- Window title
- Remove Zed sign-in menu items
- Update About dialog

**Done when:** No Zed branding visible.

---

## Future Tool Categories

These can be added to devserver-mcp as needed:

### Git Tools
- `git_status` - Current repo status
- `git_diff` - Show changes
- `git_log` - Recent commits
- `git_branch` - Branch operations

### Project Context
- `project_current` - What's open in Zed
- `project_files` - List project files
- `project_search` - Search within project

### Local Tools
- `clipboard_read/write` - System clipboard
- `notify` - Desktop notifications
- `open_url` - Open in browser

---

## Validation

```
[ ] Builds (~60 crates)
[ ] Launches to server picker
[ ] Connects to dev server
[ ] Editor/LSP/terminal work
[ ] devserver-mcp connects to remote MemPalace
[ ] Agent can use memory_* tools
[ ] Agent can use shell_run
[ ] No Zed branding
```
