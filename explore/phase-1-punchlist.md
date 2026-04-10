# Phase 1: Thin Client

## Core Features (Post-Strip)

1. **Server Picker** - Launch shows server list, not empty window
2. **MCP Proxy** - Auto-connect Claude to server's MemPalace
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

## Step 2 (OLD): Server Picker

Replace app launch flow:

```
Launch → Server Picker Modal → Select → Connect → Editor
```

Needs:
- `~/.config/devserver/servers.json` for saved servers ✅
- Simple GPUI modal with list + "Add Server" button ✅
- Connect button triggers existing Zed remote flow ✅

**Done when:** App opens to server list, connects on selection.

---

## Step 3: MCP Proxy

On connect to server:
1. Start background SSH to server's MemPalace MCP
2. Expose locally at `~/.devserver/mcp.sock`
3. User points Claude at that socket

```bash
# User's Claude config (one-time)
claude mcp add devserver -- nc -U ~/.devserver/mcp.sock
```

**Done when:** Claude queries MemPalace through connected server.

---

## Step 4: Rebrand

- App name/icon
- Window title
- Remove Zed sign-in menu items
- Update About dialog

**Done when:** No Zed branding visible.

---

## Validation

```
[ ] Builds (~60 crates)
[ ] Launches to server picker
[ ] Connects to dev server
[ ] Editor/LSP/terminal work
[ ] MCP proxy connects Claude to MemPalace
[ ] No Zed branding
```
