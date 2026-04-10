use std::sync::Arc;

use anyhow::Result;
use serde_json::{json, Value};

use crate::connection::ConnectionManager;
use crate::mcp::ToolDefinition;

pub fn tools() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition::new(
            "memory_store",
            "Store information in the shared team memory (MemPalace). Use this to persist knowledge, decisions, patterns, or context that should be available across sessions and to other team members.",
            json!({
                "type": "object",
                "properties": {
                    "content": {
                        "type": "string",
                        "description": "The information to store"
                    },
                    "tags": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional tags for categorization (e.g., 'architecture', 'bug', 'decision')"
                    },
                    "context": {
                        "type": "string",
                        "description": "Optional context about where/why this was stored"
                    }
                },
                "required": ["content"]
            }),
        ),
        ToolDefinition::new(
            "memory_recall",
            "Recall a specific memory by ID from the shared team memory.",
            json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "The memory ID to recall"
                    }
                },
                "required": ["id"]
            }),
        ),
        ToolDefinition::new(
            "memory_search",
            "Search the shared team memory for relevant information. Use this to find past decisions, patterns, bug fixes, or any stored knowledge.",
            json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Natural language search query"
                    },
                    "tags": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional tags to filter by"
                    },
                    "limit": {
                        "type": "number",
                        "description": "Maximum number of results (default: 10)"
                    }
                },
                "required": ["query"]
            }),
        ),
        ToolDefinition::new(
            "memory_forget",
            "Remove a memory from the shared team memory by ID.",
            json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "The memory ID to forget"
                    }
                },
                "required": ["id"]
            }),
        ),
    ]
}

pub async fn store(connection: &Arc<ConnectionManager>, arguments: Value) -> Result<String> {
    let content = arguments
        .get("content")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("content is required"))?;

    let tags = arguments
        .get("tags")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let context = arguments.get("context").and_then(|v| v.as_str());

    let mcp_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "store",
            "arguments": {
                "content": content,
                "tags": tags,
                "context": context
            }
        }
    });

    let response = connection
        .mempalace_request(&mcp_request.to_string())
        .await?;

    Ok(response)
}

pub async fn recall(connection: &Arc<ConnectionManager>, arguments: Value) -> Result<String> {
    let id = arguments
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("id is required"))?;

    let mcp_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "recall",
            "arguments": {
                "id": id
            }
        }
    });

    let response = connection
        .mempalace_request(&mcp_request.to_string())
        .await?;

    Ok(response)
}

pub async fn search(connection: &Arc<ConnectionManager>, arguments: Value) -> Result<String> {
    let query = arguments
        .get("query")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("query is required"))?;

    let tags = arguments.get("tags").and_then(|v| v.as_array()).map(|arr| {
        arr.iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
    });

    let limit = arguments
        .get("limit")
        .and_then(|v| v.as_u64())
        .unwrap_or(10);

    let mcp_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "search",
            "arguments": {
                "query": query,
                "tags": tags,
                "limit": limit
            }
        }
    });

    let response = connection
        .mempalace_request(&mcp_request.to_string())
        .await?;

    Ok(response)
}

pub async fn forget(connection: &Arc<ConnectionManager>, arguments: Value) -> Result<String> {
    let id = arguments
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("id is required"))?;

    let mcp_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "forget",
            "arguments": {
                "id": id
            }
        }
    });

    let response = connection
        .mempalace_request(&mcp_request.to_string())
        .await?;

    Ok(response)
}
