# Integration Steps

After individual components are tested, wire them together.

## Step 1: End-to-End Smoke Test
```
Local: provisioner create --name test-team
  → DO API creates droplet from base image
  → Cloud-init starts daemon
  → Returns IP

Local: ssh devserver-test
  → Zed connects via remote protocol
  → Edit files, LSP works

Local: claude mcp add ... (pointed at server)
  → MemPalace MCP responds
  → Can store/retrieve memories
```

## Step 2: Multi-User Test
- Two machines connect to same droplet
- Both can edit (see each other's changes via file refresh)
- Both Claude instances share same MemPalace

## Step 3: Lifecycle Test
- Create → Use → Destroy cycle
- Verify nightly backup runs
- Test restore from backup

## Step 4: Package Provisioner
- Build release binary
- Add to PATH or distribute
- Write 1-page quickstart doc

---

# Phase 1: Thin Client

Once server infra is solid, build the client.

## 1.1 Fork Zed
- Clone zed repo to new `devserver-client` repo
- Strip AI/agent crates (25+)
- Strip collab/channel/call
- Keep: gpui, editor, language, remote, terminal

## 1.2 Add Server Picker
- On launch: show list of servers (from provisioner API or local config)
- "Connect" button → Zed remote connection
- "New Server" → calls provisioner create

## 1.3 Add MCP Proxy
- Client connects to server's MemPalace
- Forwards to local Claude process
- UI indicator: "MemPalace connected"

## 1.4 Rebrand
- New app name/icon
- Remove Zed account/login
- Point docs at your stuff
