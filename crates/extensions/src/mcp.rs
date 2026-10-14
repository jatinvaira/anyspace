use anyspace_agent_core::{AgentDispatcher, DispatchError};
use anyspace_config::{OperationName, ProtocolResponse};
use serde_json::{json, Value};
use std::sync::Arc;

/// Validates tool args and forwards to the shared dispatcher. O(1) per tool.
pub struct McpAdapter {
    dispatcher: Arc<AgentDispatcher>,
}

impl McpAdapter {
    pub fn new(dispatcher: Arc<AgentDispatcher>) -> Self {
        Self { dispatcher }
    }

    pub async fn invoke_tool(
        &self,
        operation: &str,
        arguments: Value,
    ) -> Result<ProtocolResponse, DispatchError> {
        let op = OperationName::parse(operation)
            .ok_or_else(|| DispatchError::Message("unknown operation".into()))?;
        if op.requires_confirm() {
            let token = arguments.get("confirm_token").and_then(|v| v.as_str());
            if token != Some("CONFIRM") {
                return Ok(ProtocolResponse::error(
                    "mcp",
                    "denied",
                    "destructive operation requires confirm_token CONFIRM",
                ));
            }
        }
        if op == OperationName::SyncPush {
            let delete = arguments
                .get("delete")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if delete {
                let confirmed = arguments
                    .get("delete_confirmed")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if !confirmed {
                    return Ok(ProtocolResponse::error(
                        "mcp",
                        "denied",
                        "sync with delete requires delete_confirmed",
                    ));
                }
            }
        }
        self.dispatcher.dispatch(op, arguments).await
    }

    pub fn tool_catalog() -> Value {
        json!({
            "tools": OperationName::all()
                .iter()
                .map(|op| {
                    json!({
                        "name": op.as_str(),
                        "destructive": op.requires_confirm()
                    })
                })
                .collect::<Vec<_>>()
        })
    }
}
