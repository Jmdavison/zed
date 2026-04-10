# Strip Plan: Zed Thin Client

This document outlines the crate stripping strategy for creating a thin client focused on remote development server connections.

## Crate Classification

### Category 1: KEEP (Core Infrastructure) ~60 crates

These form the foundation of the thin client.

#### GPUI Framework (10 crates)
```
gpui
gpui_linux
gpui_macos
gpui_macros
gpui_platform
gpui_shared_string
gpui_tokio
gpui_util
gpui_web
gpui_wgpu
gpui_windows
```

#### Foundation Utilities (15 crates)
```
collections
util
util_macros
clock
env_var
paths
refineable
refineable/derive_refineable
scheduler
rope
sum_tree
```

#### Settings & Persistence (8 crates)
```
settings
settings_content
settings_json
settings_macros
settings_ui
db
sqlez
sqlez_macros
migrator
```

#### HTTP & Networking (6 crates)
```
http_client
http_client_tls
reqwest_client
rpc
net
proto
```

#### UI Components (12 crates)
```
ui
ui_input
ui_macros
ui_prompt
menu
panel
picker
sidebar
icons
component
assets
```

#### Theming (4 crates)
```
theme
theme_settings
syntax_theme
theme_selector
```

### Category 2: KEEP (Editor Core) ~35 crates

Essential for code editing functionality.

#### Editor (8 crates)
```
editor
multi_buffer
text
buffer_diff
streaming_diff
snippet
snippet_provider
snippets_ui
```

#### Language Support (8 crates)
```
language
language_core
languages
lsp
grammars
prettier
language_selector
language_onboarding
```

#### Project & Workspace (10 crates)
```
project
workspace
worktree
fs
session
```

#### Search & Navigation (7 crates)
```
search
fuzzy
fuzzy_nucleo
file_finder
outline
outline_panel
project_panel
project_symbols
breadcrumbs
```

### Category 3: KEEP (Remote Development) ~8 crates

Essential for connecting to dev servers.

```
remote
remote_connection
remote_server
askpass
dev_container
recent_projects
```

### Category 4: OPTIONAL KEEP (Based on Needs)

#### Git Integration (~5 crates)
```
git
git_ui
git_graph
git_hosting_providers
```

#### Terminal (~2 crates)
```
terminal
terminal_view
```

#### Debugger (~4 crates)
```
dap
dap_adapters
debugger_ui
debugger_tools
debug_adapter_extension
```

### Category 5: REMOVE (AI/Agent System) ~30 crates

```
acp_thread
acp_tools
action_log
agent
agent_servers
agent_settings
agent_ui
ai_onboarding
anthropic
aws_http_client
bedrock
cloud_api_client
cloud_api_types
cloud_llm_client
codestral
context_server
copilot
copilot_chat
copilot_ui
deepseek
edit_prediction
edit_prediction_cli
edit_prediction_context
edit_prediction_types
edit_prediction_ui
google_ai
language_model
language_model_core
language_models
language_models_cloud
lmstudio
mistral
ollama
open_ai
open_router
opencode
prompt_store
rules_library
vercel
x_ai
web_search
web_search_providers
zeta_prompt
```

### Category 6: REMOVE (Zed Collaboration) ~10 crates

```
call
channel
client
collab
collab_ui
livekit_api
livekit_client
```

### Category 7: REMOVE (Extensions) ~6 crates

```
extension
extension_api
extension_cli
extension_host
extensions_ui
language_extension
theme_extension
```

### Category 8: REMOVE (Telemetry & Auto-Update) ~8 crates

```
auto_update
auto_update_helper
auto_update_ui
crashes
feedback
telemetry
telemetry_events
```

### Category 9: REMOVE (Misc Zed-specific) ~15 crates

```
cli
command_palette
command_palette_hooks
component_preview
csv_preview
docs_preprocessor
eval_cli
eval_utils
feature_flags
image_viewer
inspector_ui
install_cli
journal
keymap_editor
markdown
markdown_preview
media
notifications
onboarding
repl
svg_preview
system_specs
tab_switcher
tasks_ui
vim
vim_mode_setting
which_key
zed_credentials_provider
```

---

## Strip Script

```bash
#!/bin/bash
# strip-zed.sh - Create thin client from Zed codebase

set -e

# Clone fresh if needed
if [ ! -d "devserver-client" ]; then
    git clone https://github.com/zed-industries/zed.git devserver-client
fi

cd devserver-client

# === REMOVE AI/AGENT CRATES ===
rm -rf crates/acp_thread
rm -rf crates/acp_tools
rm -rf crates/action_log
rm -rf crates/agent
rm -rf crates/agent_servers
rm -rf crates/agent_settings
rm -rf crates/agent_ui
rm -rf crates/ai_onboarding
rm -rf crates/anthropic
rm -rf crates/aws_http_client
rm -rf crates/bedrock
rm -rf crates/codestral
rm -rf crates/context_server
rm -rf crates/copilot
rm -rf crates/copilot_chat
rm -rf crates/copilot_ui
rm -rf crates/deepseek
rm -rf crates/edit_prediction
rm -rf crates/edit_prediction_cli
rm -rf crates/edit_prediction_context
rm -rf crates/edit_prediction_types
rm -rf crates/edit_prediction_ui
rm -rf crates/google_ai
rm -rf crates/language_model
rm -rf crates/language_model_core
rm -rf crates/language_models
rm -rf crates/language_models_cloud
rm -rf crates/lmstudio
rm -rf crates/mistral
rm -rf crates/ollama
rm -rf crates/open_ai
rm -rf crates/open_router
rm -rf crates/opencode
rm -rf crates/prompt_store
rm -rf crates/rules_library
rm -rf crates/vercel
rm -rf crates/x_ai
rm -rf crates/web_search
rm -rf crates/web_search_providers
rm -rf crates/zeta_prompt
rm -rf crates/cloud_api_client
rm -rf crates/cloud_api_types
rm -rf crates/cloud_llm_client

# === REMOVE COLLABORATION CRATES ===
rm -rf crates/call
rm -rf crates/channel
rm -rf crates/client
rm -rf crates/collab
rm -rf crates/collab_ui
rm -rf crates/livekit_api
rm -rf crates/livekit_client

# === REMOVE EXTENSION CRATES ===
rm -rf crates/extension
rm -rf crates/extension_api
rm -rf crates/extension_cli
rm -rf crates/extension_host
rm -rf crates/extensions_ui
rm -rf crates/language_extension
rm -rf crates/theme_extension

# === REMOVE TELEMETRY/CRASHES ===
rm -rf crates/auto_update
rm -rf crates/auto_update_helper
rm -rf crates/auto_update_ui
rm -rf crates/crashes
rm -rf crates/feedback
rm -rf crates/telemetry
rm -rf crates/telemetry_events

# === REMOVE MISC ZED-SPECIFIC ===
rm -rf crates/cli
rm -rf crates/journal
rm -rf crates/onboarding
rm -rf crates/repl
rm -rf crates/vim
rm -rf crates/vim_mode_setting
rm -rf crates/zed_credentials_provider
rm -rf crates/feature_flags

# === REMOVE EXTENSIONS DIRECTORY ===
rm -rf extensions/

echo "Crates stripped. Now update Cargo.toml and fix imports."
```

---

## Post-Strip Tasks

### 1. Update Root Cargo.toml

Remove deleted crates from `[workspace]` members and `[workspace.dependencies]`.

### 2. Fix Import Errors

The following crates will have broken imports that need fixing:

1. **`crates/zed/src/main.rs`** - Heavy rewrite needed:
   - Remove agent/AI imports
   - Remove collab imports
   - Remove telemetry
   - Add server picker initialization

2. **`crates/project/`** - Remove client dependency:
   - Remove `client::Client` usage
   - Remove telemetry calls

3. **`crates/workspace/`** - Remove collaboration features:
   - Remove collab_ui references
   - Remove channel_view

4. **`crates/editor/`** - Remove AI features:
   - Remove edit_prediction imports
   - Remove copilot references

### 3. Create New Thin Client Entry Point

Replace `crates/zed/src/main.rs` with simplified version that:
- Initializes GPUI
- Shows Server Picker on launch
- Connects to selected server
- Opens remote workspace

---

## Validation Checklist

```
[ ] cargo check -p gpui passes
[ ] cargo check -p editor passes
[ ] cargo check -p workspace passes
[ ] cargo check -p remote passes
[ ] cargo build -p zed passes (after main.rs rewrite)
[ ] App launches and shows server picker
[ ] Can connect to remote server
[ ] Editor/LSP/terminal work on remote project
```

---

## Estimated Crate Counts

| Category | Count |
|----------|-------|
| KEEP (Core) | ~60 |
| KEEP (Editor) | ~35 |
| KEEP (Remote) | ~8 |
| OPTIONAL (Git/Terminal/Debug) | ~11 |
| **Total Keep** | **~105-115** |
| REMOVE | ~85+ |
| **Original Zed** | **~200** |

This reduces the codebase by ~40-45%.
