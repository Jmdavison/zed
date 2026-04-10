# Zed Editor Codebase Architecture Outline

This document provides a high-level overview of the Zed editor codebase for the purpose of understanding what components could be stripped out vs what is essential core infrastructure for building a custom desktop application.

## Directory Structure

```
zed/
├── crates/           # All Rust crates (200+ crates)
├── extensions/       # Built-in WASM extensions
├── script/           # Build and utility scripts
├── docs/             # Documentation
└── tooling/          # Development tooling
```

---

## Part 1: Core Infrastructure (Reusable for Custom Apps)

These components form the foundation and could be extracted for building other desktop applications.

### 1.1 GPUI - The UI Framework

GPUI is Zed's custom GPU-accelerated UI framework. This is the most important reusable component.

| Crate | Purpose |
|-------|---------|
| `gpui` | Main framework: Entity-based state, Render traits, Actions, Events, Flexbox layout |
| `gpui_platform` | Platform abstraction layer |
| `gpui_macos` | macOS Cocoa/Metal implementation |
| `gpui_windows` | Windows DirectX/WinRT implementation |
| `gpui_linux` | X11/Wayland implementation |
| `gpui_web` | WebAssembly target |
| `gpui_macros` | Procedural macros for `#[derive(IntoElement)]` etc. |
| `gpui_shared_string` | Efficient `Arc<str>` string type |
| `gpui_wgpu` | WGPU graphics backend |
| `gpui_tokio` | Tokio executor integration |

**Key Concepts:**
- `Entity<T>` - Handle to stateful component
- `Render` trait - For views that need `Context<T>`
- `RenderOnce` trait - For stateless components
- `Window` - Window management and focus
- Actions - Keyboard/command dispatch system

### 1.2 Text Processing

Efficient data structures for large text manipulation.

| Crate | Purpose |
|-------|---------|
| `text` | Core text buffer operations |
| `rope` | B-tree rope for large documents |
| `sum_tree` | Concurrent-friendly B-tree (published to crates.io) |
| `buffer_diff` | Text diffing |
| `streaming_diff` | Streaming diff for real-time updates |

### 1.3 Settings System

Hot-reloadable JSON-based configuration.

| Crate | Purpose |
|-------|---------|
| `settings` | Core settings with file watching |
| `settings_json` | JSON parsing (lenient mode) |
| `settings_macros` | Derive macros for settings types |

### 1.4 Database/Persistence

Local data storage.

| Crate | Purpose |
|-------|---------|
| `db` | SQLite database abstraction |
| `sqlez` | Thin SQLite wrapper |
| `sqlez_macros` | Schema definition macros |
| `migrator` | Schema migrations |

### 1.5 HTTP and Networking

| Crate | Purpose |
|-------|---------|
| `http_client` | Platform-agnostic HTTP interface |
| `http_client_tls` | TLS support |
| `reqwest_client` | Reqwest implementation |
| `rpc` | Binary RPC protocol |
| `net` | Network utilities |

### 1.6 Foundation Utilities

| Crate | Purpose |
|-------|---------|
| `collections` | HashMap/BTreeMap wrappers |
| `util` | General utilities |
| `util_macros` | Utility macros |
| `scheduler` | Task scheduling, timers |
| `clock` | Time utilities |
| `refineable` | Type-safe partial updates |
| `paths` | Path utilities |
| `env_var` | Environment variable access |

### 1.7 UI Components Library

Reusable UI components built on GPUI.

| Crate | Purpose |
|-------|---------|
| `ui` | Core component library |
| `ui_macros` | UI building macros |
| `ui_input` | Input components |
| `ui_prompt` | Dialog/prompt components |
| `menu` | Menu system |
| `panel` | Panel framework |
| `picker` | Selection picker |
| `component` | Component registration system |

### 1.8 Theming

| Crate | Purpose |
|-------|---------|
| `theme` | Theme engine |
| `syntax_theme` | Syntax highlighting colors |
| `theme_settings` | Theme configuration |

---

## Part 2: Editor Infrastructure (Potentially Reusable)

These are more editor-specific but could be useful for text-heavy applications.

### 2.1 Language Support

| Crate | Purpose |
|-------|---------|
| `language` | Language definitions, Tree-sitter integration |
| `language_core` | Core language abstractions |
| `languages` | Built-in language grammars |
| `lsp` | Language Server Protocol client |

### 2.2 File System

| Crate | Purpose |
|-------|---------|
| `fs` | Virtual filesystem interface |
| `worktree` | File tree with watching/indexing |

### 2.3 Git Integration

| Crate | Purpose |
|-------|---------|
| `git` | Git operations via libgit2 |
| `git_ui` | Git UI panels |
| `git_graph` | Commit graph visualization |
| `git_hosting_providers` | GitHub/GitLab/Gitea integration |

### 2.4 Search

| Crate | Purpose |
|-------|---------|
| `search` | Multi-buffer search/replace |
| `fuzzy` | Fuzzy matching |
| `fuzzy_nucleo` | Nucleo fuzzy engine |

### 2.5 Terminal

| Crate | Purpose |
|-------|---------|
| `terminal` | Terminal emulation (Alacritty-based) |
| `terminal_view` | Terminal UI |

---

## Part 3: Editor Application (Zed-Specific)

These are specific to Zed as an editor and would likely be removed for a custom app.

### 3.1 Core Editor

| Crate | Purpose |
|-------|---------|
| `editor` | Full code editor component |
| `multi_buffer` | Multi-buffer management |
| `workspace` | Workspace container |
| `project` | Project abstraction |
| `session` | App session management |

### 3.2 AI/Agent System

| Crate | Purpose |
|-------|---------|
| `language_model` | Abstract LLM interface |
| `language_models` | Provider registry |
| `agent` | Agent orchestration |
| `agent_ui` | Agent panel |
| `edit_prediction` | AI edit suggestions |
| Provider crates: `anthropic`, `open_ai`, `google_ai`, `ollama`, etc. |

### 3.3 Collaboration

| Crate | Purpose |
|-------|---------|
| `collab` | Collaboration server |
| `client` | Server connection |
| `channel` | Real-time channels |
| `call` | Voice/video via LiveKit |

### 3.4 Debug Adapter

| Crate | Purpose |
|-------|---------|
| `dap` | Debug Adapter Protocol |
| `dap_adapters` | Adapter configurations |
| `debugger_ui` | Debugger UI |

### 3.5 Extension System

| Crate | Purpose |
|-------|---------|
| `extension` | WASM extension runtime |
| `extension_host` | Extension process management |
| `extension_api` | Extension API surface |
| `extensions_ui` | Extension management UI |

### 3.6 Editor UI Panels

| Crate | Purpose |
|-------|---------|
| `project_panel` | File explorer |
| `outline_panel` | Code outline/symbols |
| `breadcrumbs` | Path breadcrumbs |
| `command_palette` | Command palette |
| `file_finder` | Quick file open |
| `diagnostics` | Error/warning display |
| `vim` | Vim mode |

---

## Part 4: Dependency Analysis

### Minimal Core for a Desktop App

To build a basic desktop app, you need:

```
gpui (+ platform crates)
├── collections
├── util
├── scheduler
├── http_client (optional)
└── settings (optional)
```

### Dependency Layers

```
Layer 0: Foundation
  collections, util, rope, sum_tree, gpui_shared_string

Layer 1: Infrastructure
  gpui, settings, db, scheduler

Layer 2: Domain
  text, language, lsp, fs, git

Layer 3: Application
  editor, workspace, project, worktree

Layer 4: Features
  agent, collab, terminal, debugger, extensions
```

---

## Part 5: Stripping Strategy

### Minimum Viable Desktop App

Keep:
- `gpui` + platform crates
- `collections`, `util`, `scheduler`
- `ui` components (optional but helpful)
- `settings` (optional)
- `theme` (optional)

Remove:
- All `editor`, `workspace`, `project` crates
- All AI/agent crates
- All collaboration crates
- All language/LSP crates
- All git crates
- Terminal, debugger, extensions

### With Text Editing

Add:
- `text`, `rope`, `sum_tree`
- `editor` (heavily customized)
- `language` (if syntax highlighting needed)

### With File Management

Add:
- `fs`, `worktree`
- `project_panel` (or custom)

---

## Part 6: Key Entry Points

### Application Initialization

**File:** `crates/zed/src/main.rs`

Initialization sequence:
1. CLI mode detection
2. Crash handler setup
3. Database initialization
4. Asset loading
5. Settings loading
6. Theme loading
7. Language registry (editor-specific)
8. Extension host (editor-specific)
9. Workspace restoration (editor-specific)
10. GPUI app run

For a custom app, you would:
1. Initialize GPUI with `App::new()`
2. Load any settings/themes
3. Create your root entity/view
4. Run the event loop

### Minimal GPUI App Example

```rust
use gpui::*;

struct MyApp {
    message: SharedString,
}

impl Render for MyApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(self.message.clone())
    }
}

fn main() {
    App::new().run(|cx| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| MyApp {
                message: "Hello, World!".into(),
            })
        });
    });
}
```

---

## Part 7: Crate Count by Category

| Category | Count | Notes |
|----------|-------|-------|
| GPUI Core | ~10 | Essential for any app |
| Foundation | ~15 | Utilities, collections |
| Text Processing | ~5 | For text-heavy apps |
| Language/LSP | ~10 | Editor-specific |
| Editor Core | ~10 | Zed editor |
| AI/Agent | ~25+ | LLM providers + agent system |
| Collaboration | ~5 | Real-time collab |
| UI Components | ~20 | Reusable panels/pickers |
| Debugger | ~5 | DAP integration |
| Git | ~5 | Version control |
| Terminal | ~2 | Terminal emulation |
| Extensions | ~5 | WASM plugins |
| Settings/Theme | ~10 | Configuration |
| Telemetry/Infra | ~15 | Logging, crashes, etc. |

**Total: ~200+ crates**

---

## Part 8: Your Use Case - Code Dev Environment + Custom Server

Based on your clarified requirements:
- Full code development environment (syntax highlighting, LSP, etc.)
- Tightly coupled to YOUR shared development server (not Zed's collab)
- Custom functionality and simple GUI
- Local features/interactions

### What You're Replacing

Zed's collaboration is built into several crates:
- `client` - Connection to zed.dev servers
- `collab` - Collaboration server implementation
- `channel` - Real-time channels
- `call` - Voice/video via LiveKit
- `rpc` - Zed's specific RPC protocol

The challenge: `project` and `workspace` both depend on `client`.

### Recommended Approach: Fork + Replace Client Layer

#### Keep (Code Development Core) ~60-80 crates

```
Editor Stack:
  editor, multi_buffer
  text, rope, sum_tree, buffer_diff

Language Support:
  language, language_core, languages (tree-sitter grammars)
  lsp (LSP client)

Project/File Management:
  project (fork to remove client dep)
  workspace (fork to remove client dep)
  worktree, fs

UI Framework:
  gpui + platform crates
  ui, theme, menu, panel, picker
  settings, db

Git (optional but useful):
  git, git_ui

Search:
  search, fuzzy, fuzzy_nucleo, file_finder

Terminal (optional):
  terminal, terminal_view

Debugger (optional):
  dap, dap_adapters, debugger_ui
```

#### Strip (~120-140 crates)

```
Zed Collaboration (REPLACE with your server):
  client, collab, channel, call
  livekit_client
  cloud_api_client, cloud_api_types, cloud_llm_client

AI/Agent System (25+ crates):
  agent, agent_ui, agent_settings, agent_servers
  language_model, language_models
  anthropic, open_ai, google_ai, ollama, copilot, etc.
  edit_prediction, edit_prediction_ui
  acp_thread, acp_tools, action_log

Extensions (unless you want plugins):
  extension, extension_host, extension_api, extensions_ui

Telemetry:
  telemetry, telemetry_events, crashes

Misc Zed-specific:
  auto_update, auto_update_ui
  feedback, onboarding, ai_onboarding
  zed (main app crate - you write your own)
```

### Architecture

```
┌──────────────────────────────────────────────────────────────┐
│                     Your App (new crate)                     │
├──────────────────────────────────────────────────────────────┤
│  ┌─────────────────┐    ┌─────────────────────────────────┐  │
│  │   Your Server   │◄──►│     Custom Client Layer         │  │
│  │   Connection    │    │  (replaces Zed's client crate)  │  │
│  └─────────────────┘    └─────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────────┐    │
│  │              workspace (forked)                       │    │
│  │   - Remove client dependency                         │    │
│  │   - Add hooks for your server events                 │    │
│  └──────────────────────────────────────────────────────┘    │
├──────────────────────────────────────────────────────────────┤
│  ┌─────────────┐ ┌─────────────┐ ┌────────────────────────┐  │
│  │   editor    │ │   project   │ │   language + lsp       │  │
│  │             │ │  (forked)   │ │                        │  │
│  └─────────────┘ └─────────────┘ └────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│  ┌─────────┐ ┌──────────┐ ┌─────────┐ ┌─────────────────┐   │
│  │  GPUI   │ │ text/rope│ │   ui    │ │  theme/settings │   │
│  └─────────┘ └──────────┘ └─────────┘ └─────────────────┘   │
└──────────────────────────────────────────────────────────────┘
```

### Implementation Steps

**Step 1: Fork project and workspace crates**

These crates have `client` as a dependency. You need to:
1. Copy `crates/project` → `crates/your_project`
2. Copy `crates/workspace` → `crates/your_workspace`
3. Remove `client` dependency from both
4. Replace client-related code with your server integration

**Step 2: Create your client layer**

```rust
// your_client/src/lib.rs
pub struct DevServerClient {
    connection: WebSocket,
    // Your server-specific state
}

impl DevServerClient {
    pub async fn connect(url: &str) -> Result<Self> { ... }

    // File sync
    pub async fn open_file(&self, path: &Path) -> Result<FileContents> { ... }
    pub async fn save_file(&self, path: &Path, contents: &str) -> Result<()> { ... }

    // Real-time collaboration (if needed)
    pub fn subscribe_to_edits(&self, file_id: FileId) -> impl Stream<Item = Edit> { ... }
    pub async fn send_edit(&self, file_id: FileId, edit: Edit) -> Result<()> { ... }

    // Your custom functionality
    pub async fn run_task(&self, task: Task) -> Result<TaskOutput> { ... }
}
```

**Step 3: Wire up to editor events**

```rust
// In your forked project crate
impl Project {
    pub fn open_buffer(
        &mut self,
        path: &Path,
        server: &DevServerClient,  // Your client instead of Zed's
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<Buffer>>> {
        cx.spawn(|this, mut cx| async move {
            // Fetch from YOUR server
            let contents = server.open_file(path).await?;

            // Create buffer
            this.update(&mut cx, |this, cx| {
                let buffer = cx.new(|cx| Buffer::new(contents));
                this.buffers.insert(path.to_owned(), buffer.clone());
                Ok(buffer)
            })?
        })
    }
}
```

**Step 4: Create your main app**

```rust
// your_app/src/main.rs
fn main() {
    App::new().run(|cx| {
        // Initialize your server connection
        let server = cx.spawn(|cx| async {
            DevServerClient::connect("wss://your-server.com").await
        });

        // Set up workspace with your project
        cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| {
                YourWorkspace::new(server, window, cx)
            })
        });
    });
}
```

### What You Keep vs Strip

| Category | Keep | Strip |
|----------|------|-------|
| Editor core | editor, multi_buffer, text, rope | - |
| Language support | language, lsp, languages | - |
| Project management | project (forked), workspace (forked), worktree, fs | - |
| UI | gpui, ui, theme, panels | - |
| Git | git, git_ui (optional) | - |
| Terminal | terminal (optional) | - |
| Debugger | dap, debugger_ui (optional) | - |
| Zed collab | - | client, collab, channel, call |
| AI | - | ALL agent/LLM crates (25+) |
| Extensions | - | extension system (5 crates) |
| Telemetry | - | telemetry, crashes |
| Zed app | - | zed crate (write your own) |

### Estimated Results

| Metric | Full Zed | Your IDE |
|--------|----------|----------|
| Crates | ~200 | ~60-80 |
| Binary size | ~100MB | ~40-60MB |
| Compile time | ~5-10 min | ~3-5 min |
| LSP support | Yes | Yes |
| Syntax highlighting | Yes | Yes |
| Multi-cursor | Yes | Yes |
| Git integration | Yes | Yes (if kept) |
| AI features | Yes | No |
| Zed collab | Yes | No (your server) |

### Key Files to Modify

1. **`crates/project/src/project.rs`** - Remove `client::Client` usage, add your server hooks
2. **`crates/workspace/src/workspace.rs`** - Remove client dependency, simplify
3. **Create `crates/your_client/`** - Your server integration
4. **Create `crates/your_app/`** - Your main application

### Forking Complexity

The `client` dependency is used for:
- User authentication (remove)
- Remote projects (remove or replace)
- Telemetry (remove)
- Feature flags (simplify or remove)

In `project`, the main client usages are:
- `client.request()` for remote operations
- `client.subscribe()` for real-time updates

You'd replace these with your own server client methods.

---

## Part 8b: Shared Dev Environment + AI Memory Architecture

A more sophisticated architecture: shared development server with centralized AI memory.

### The Vision

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         SHARED DEV SERVER                                    │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────────────────┐  │
│  │   Codebase      │  │  Zed Remote     │  │     MemPalace MCP Server    │  │
│  │   (git repo)    │  │  Backend        │  │     (shared team memory)    │  │
│  │                 │  │                 │  │                             │  │
│  │  /projects/     │  │  Handles file   │  │  - Project context          │  │
│  │  /shared/       │  │  ops, LSP,      │  │  - Architecture decisions   │  │
│  │                 │  │  terminals      │  │  - Code patterns            │  │
│  │                 │  │                 │  │  - Bug histories            │  │
│  │                 │  │                 │  │  - Team conventions         │  │
│  └─────────────────┘  └─────────────────┘  └─────────────────────────────┘  │
│          │                    │                         │                    │
└──────────┼────────────────────┼─────────────────────────┼────────────────────┘
           │                    │                         │
           │         SSH/WebSocket                  MCP over WS/SSH
           │                    │                         │
    ┌──────┴────────────────────┴─────────────────────────┴──────┐
    │                        NETWORK                              │
    └──────┬────────────────────┬─────────────────────────┬──────┘
           │                    │                         │
           ▼                    ▼                         ▼
┌─────────────────────┐ ┌─────────────────────┐ ┌─────────────────────┐
│   Developer A       │ │   Developer B       │ │   Developer C       │
│   Local Machine     │ │   Local Machine     │ │   Local Machine     │
│  ┌───────────────┐  │ │  ┌───────────────┐  │ │  ┌───────────────┐  │
│  │  Thin Zed     │  │ │  │  Thin Zed     │  │ │  │  Thin Zed     │  │
│  │  Client GUI   │  │ │  │  Client GUI   │  │ │  │  Client GUI   │  │
│  └───────┬───────┘  │ │  └───────┬───────┘  │ │  └───────┬───────┘  │
│          │          │ │          │          │ │          │          │
│  ┌───────▼───────┐  │ │  ┌───────▼───────┐  │ │  ┌───────▼───────┐  │
│  │ Claude Code   │  │ │  │ Claude Code   │  │ │  │ Claude Code   │  │
│  │ (own account) │  │ │  │ (own account) │  │ │  │ (own account) │  │
│  │               │  │ │  │               │  │ │  │               │  │
│  │ MCP connected │  │ │  │ MCP connected │  │ │  │ MCP connected │  │
│  │ to server's   │  │ │  │ to server's   │  │ │  │ to server's   │  │
│  │ MemPalace ────┼──┼─┼──┼───────────────┼──┼─┼──┼───────────────│  │
│  └───────────────┘  │ │  └───────────────┘  │ │  └───────────────┘  │
└─────────────────────┘ └─────────────────────┘ └─────────────────────┘
```

### What Each Component Does

**Shared Dev Server:**
- Hosts the actual codebase
- Runs LSP servers, build tools, terminals
- Runs MemPalace MCP server with shared team memory
- Handles file sync and collaboration

**Local Thin Client (Your Stripped Zed Fork):**
- GPU-accelerated editor UI (GPUI)
- Manages Claude authentication (each dev's own subscription)
- Connects to remote server for file/project operations
- Proxies MCP connection to server's MemPalace

**Each Dev's Claude:**
- Uses their own Claude subscription (no shared API costs)
- Connected to the SAME MemPalace instance on server
- Can read/write shared team knowledge
- Learns from everyone's interactions

### Key Benefits

| Benefit | Description |
|---------|-------------|
| Shared context | All devs' agents know about architecture decisions, past bugs, conventions |
| Individual billing | Each dev uses their own Claude subscription |
| Centralized memory | MemPalace on server = single source of truth |
| No local compute | Heavy LSP/build runs on server |
| Thin client | Local app is just UI + Claude connection |

### MCP Transport Options

MemPalace typically uses stdio, but for remote access you need network transport:

**Option 1: SSH Tunnel (Simple)**
```bash
# On dev machine, tunnel to server's MCP
ssh -L 9999:localhost:9999 devserver

# Configure Claude to use tunneled MCP
claude mcp add mempalace-remote -- nc localhost 9999
```

**Option 2: WebSocket Proxy (Better)**
```
Server runs: mempalace-ws-proxy --port 8765
Client connects: ws://devserver:8765/mcp
```

**Option 3: Built into Your Client (Best)**
```rust
// Your thin client handles MCP proxying
struct McpProxy {
    server_connection: WebSocket,  // To dev server
    claude_stdio: StdioTransport,  // To local Claude
}

impl McpProxy {
    // Forwards MCP messages between Claude and remote MemPalace
    async fn run(&mut self) {
        loop {
            select! {
                msg = self.claude_stdio.recv() => {
                    self.server_connection.send(msg).await;
                }
                msg = self.server_connection.recv() => {
                    self.claude_stdio.send(msg).await;
                }
            }
        }
    }
}
```

### Implementation with Zed's Remote Crate

Zed already has remote development support. You could leverage:

```
crates/remote/         - Remote project support
crates/remote_server/  - Server-side component
```

**Extend rather than replace:**

1. Keep Zed's `remote` infrastructure for file/LSP/terminal
2. Add MCP proxying to the remote protocol
3. Your thin client becomes: Zed Remote Client + MCP Proxy + Claude Auth

### Crate Organization

```
your-dev-platform/
├── crates/
│   ├── thin_client/          # Your main app (stripped Zed UI)
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── claude_auth.rs      # Claude subscription management
│   │   │   ├── mcp_proxy.rs        # Proxy to server's MemPalace
│   │   │   └── server_connection.rs
│   │   └── Cargo.toml
│   │
│   ├── dev_server/           # Server component
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── mempalace_host.rs   # Runs MemPalace MCP
│   │   │   ├── project_host.rs     # Hosts projects
│   │   │   └── client_manager.rs   # Manages connected devs
│   │   └── Cargo.toml
│   │
│   └── shared_protocol/      # Shared types between client/server
│       ├── src/
│       │   ├── messages.rs
│       │   └── mcp_transport.rs
│       └── Cargo.toml
│
├── # ... kept Zed crates (gpui, editor, language, etc.)
```

### What MemPalace Would Store (Shared Team Knowledge)

```
MemPalace Server
├── Architecture Decisions
│   ├── "We use Repository pattern for data access"
│   ├── "All API endpoints go through /api/v1/"
│   └── "Error handling uses Result<T, AppError>"
│
├── Code Patterns
│   ├── "For new entities, copy user.rs as template"
│   ├── "Tests live in tests/ not alongside code"
│   └── "Use cx.spawn for async in GPUI"
│
├── Bug History
│   ├── "Issue #234: Race condition in WebSocket reconnect"
│   ├── "Issue #567: Memory leak in editor dispose"
│   └── Solutions and root causes
│
├── Team Conventions
│   ├── "PR titles use imperative mood"
│   ├── "Max 80 char line width"
│   └── "No force push to main"
│
└── Project Context
    ├── Current sprint goals
    ├── In-progress features
    └── Known tech debt
```

### How Agents Would Use It

**Developer A asks their Claude:**
> "How should I implement the new payment feature?"

**Claude queries MemPalace and knows:**
- Team uses Repository pattern (from Architecture Decisions)
- Similar feature (subscriptions) was done in `billing/` (from Code Patterns)
- There was a bug with async payment webhooks before (from Bug History)
- Current sprint focuses on reliability (from Project Context)

**Claude responds with team-aware guidance**, not generic advice.

**Then Developer A's implementation gets stored:**
- Decisions made
- Patterns used
- Any issues encountered

**Developer B's Claude can later access this** when working on related code.

### Security Considerations

| Concern | Mitigation |
|---------|------------|
| Memory access control | MemPalace could have per-user or per-project partitions |
| Sensitive data | Don't store secrets; use references to vault |
| Claude API keys | Each dev's local machine; never sent to server |
| Server access | Standard SSH/auth; same as any dev server |

### Minimal Client Features

Your thin client needs:
1. **GPUI rendering** - Editor UI
2. **Remote protocol** - Connect to dev server
3. **MCP proxy** - Bridge Claude to server's MemPalace
4. **Claude auth UI** - Login/manage Claude subscription
5. **Basic settings** - Server URL, preferences

It does NOT need:
- Local LSP
- Local git
- Local file watching
- AI/agent crates (Claude runs separately)
- Full workspace/project (server handles this)

---

## Part 9: General Recommendations

### For a Custom Desktop App

1. **Start with GPUI examples** in `crates/gpui/examples/`
2. **Copy the gpui crate family** (gpui, gpui_platform, gpui_macos/windows/linux)
3. **Include foundation crates**: collections, util, scheduler
4. **Optionally include**: ui, theme, settings for rapid development
5. **Create new Cargo.toml** with only needed dependencies

### Complexity Estimates

| Goal | Crates Needed | Complexity |
|------|---------------|------------|
| Basic windowed app | ~5-8 | Low |
| App with settings/themes | ~15-20 | Medium |
| Text editor (no LSP) | ~25-30 | Medium-High |
| Full IDE features | ~100+ | High |

### Key Files to Study

- `crates/gpui/src/app.rs` - Application lifecycle
- `crates/gpui/src/window.rs` - Window management
- `crates/gpui/src/element.rs` - Element system
- `crates/gpui/src/styled.rs` - Tailwind-like styling
- `crates/zed/src/main.rs` - Full app initialization
- `crates/ui/src/` - Component examples
