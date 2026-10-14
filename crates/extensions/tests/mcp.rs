use anyspace_agent_core::AgentDispatcher;
use anyspace_extensions::McpAdapter;
use std::sync::Arc;

#[tokio::test]
async fn mcp_denies_remove_without_confirm() {
    let dispatcher = Arc::new(AgentDispatcher::new());
    let mcp = McpAdapter::new(dispatcher);
    let resp = mcp
        .invoke_tool("workspace.remove", serde_json::json!({ "name": "x" }))
        .await
        .unwrap();
    assert!(!resp.ok);
}
