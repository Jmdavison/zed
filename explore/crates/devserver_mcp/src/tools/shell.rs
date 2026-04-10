use std::sync::Arc;

use anyhow::Result;
use serde_json::{json, Value};

use crate::connection::ConnectionManager;
use crate::mcp::ToolDefinition;

pub fn tools() -> Vec<ToolDefinition> {
    vec![ToolDefinition::new(
        "shell_run",
        "Run a shell command on the remote dev server. Returns stdout/stderr. Use this for programmatic command execution (not interactive).",
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The shell command to execute"
                },
                "working_dir": {
                    "type": "string",
                    "description": "Optional working directory for the command"
                }
            },
            "required": ["command"]
        }),
    )]
}

pub async fn run(connection: &Arc<ConnectionManager>, arguments: Value) -> Result<String> {
    let command = arguments
        .get("command")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("command is required"))?;

    let working_dir = arguments.get("working_dir").and_then(|v| v.as_str());

    let full_command = match working_dir {
        Some(dir) => format!("cd {} && {}", shell_escape(dir), command),
        None => command.to_string(),
    };

    let output = connection.run_remote_command(&full_command).await?;

    Ok(output)
}

fn shell_escape(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
