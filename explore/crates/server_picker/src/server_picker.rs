pub mod config;

pub use config::{ServerConfig, ServersFile};

// The UI component below requires Zed dependencies (gpui, ui, workspace, etc.)
// It's provided as a template for integration into the stripped Zed codebase.
//
// To use this code:
// 1. Add the Zed crate dependencies to Cargo.toml
// 2. Uncomment the `mod picker_ui;` line below
// 3. The picker_ui module contains the GPUI modal implementation

// mod picker_ui;
// pub use picker_ui::{init, open_server_picker, ServerPicker};
