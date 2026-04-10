use std::sync::Arc;

use anyhow::Result;
use serde_json::json;

use crate::connection::ConnectionManager;
use crate::mcp::ToolDefinition;

pub fn tools() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition::new(
            "server_list",
            "List all configured dev servers.",
            json!({
                "type": "object",
                "properties": {}
            }),
        ),
        ToolDefinition::new(
            "server_current",
            "Get information about the currently connected dev server.",
            json!({
                "type": "object",
                "properties": {}
            }),
        ),
        ToolDefinition::new(
            "server_status",
            "Check the connection status and health of the current dev server.",
            json!({
                "type": "object",
                "properties": {}
            }),
        ),
    ]
}

pub async fn list(connection: &Arc<ConnectionManager>) -> Result<String> {
    let servers = connection.list_servers().await;

    let server_list: Vec<_> = servers
        .iter()
        .map(|s| {
            json!({
                "id": s.id,
                "name": s.name,
                "host": s.host,
                "port": s.port,
                "username": s.username,
                "default": s.default.unwrap_or(false),
                "last_connected": s.last_connected
            })
        })
        .collect();

    Ok(serde_json::to_string_pretty(&json!({
        "servers": server_list,
        "count": server_list.len()
    }))?)
}

pub async fn current(connection: &Arc<ConnectionManager>) -> Result<String> {
    match connection.current_server().await {
        Some(server) => Ok(serde_json::to_string_pretty(&json!({
            "id": server.id,
            "name": server.name,
            "host": server.host,
            "port": server.port,
            "username": server.username,
            "default_path": server.default_path,
            "connected": true
        }))?),
        None => Ok(json!({
            "error": "No server configured",
            "connected": false
        })
        .to_string()),
    }
}

pub async fn status(connection: &Arc<ConnectionManager>) -> Result<String> {
    let server = match connection.current_server().await {
        Some(s) => s,
        None => {
            return Ok(json!({
                "status": "disconnected",
                "error": "No server configured"
            })
            .to_string())
        }
    };

    match connection
        .run_remote_command("echo 'ok' && uptime")
        .await
    {
        Ok(output) => {
            let lines: Vec<&str> = output.trim().lines().collect();
            let uptime = lines.get(1).unwrap_or(&"unknown");

            Ok(serde_json::to_string_pretty(&json!({
                "status": "connected",
                "server": {
                    "id": server.id,
                    "name": server.name,
                    "host": server.host
                },
                "uptime": uptime.trim()
            }))?)
        }
        Err(e) => Ok(json!({
            "status": "error",
            "server": {
                "id": server.id,
                "name": server.name,
                "host": server.host
            },
            "error": e.to_string()
        })
        .to_string()),
    }
}
