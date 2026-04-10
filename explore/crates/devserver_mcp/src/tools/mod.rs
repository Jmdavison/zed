mod memory;
mod server;
mod shell;

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value;

use crate::connection::ConnectionManager;
use crate::mcp::ToolDefinition;

pub struct ToolRegistry {
    connection: Arc<ConnectionManager>,
}

impl ToolRegistry {
    pub fn new(connection: ConnectionManager) -> Self {
        Self {
            connection: Arc::new(connection),
        }
    }

    pub fn list_tools(&self) -> Vec<ToolDefinition> {
        let mut tools = Vec::new();
        tools.extend(memory::tools());
        tools.extend(server::tools());
        tools.extend(shell::tools());
        tools
    }

    pub async fn call_tool(&self, name: &str, arguments: Value) -> Result<String> {
        match name {
            // Memory tools
            "memory_store" => memory::store(&self.connection, arguments).await,
            "memory_recall" => memory::recall(&self.connection, arguments).await,
            "memory_search" => memory::search(&self.connection, arguments).await,
            "memory_forget" => memory::forget(&self.connection, arguments).await,

            // Server tools
            "server_list" => server::list(&self.connection).await,
            "server_current" => server::current(&self.connection).await,
            "server_status" => server::status(&self.connection).await,

            // Shell tools
            "shell_run" => shell::run(&self.connection, arguments).await,

            _ => anyhow::bail!("Unknown tool: {}", name),
        }
    }
}
