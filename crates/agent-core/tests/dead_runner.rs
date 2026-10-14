use anyspace_agent_core::AgentDispatcher;
use anyspace_config::OperationName;
use serde_json::json;

#[tokio::test]
async fn dead_runner_returns_unavailable_not_running() {
    let dispatch = AgentDispatcher::new();
    let resp = dispatch
        .dispatch(
            OperationName::WorkspaceStart,
            json!({
                "name": "nonexistent-workspace-xyz",
                "idempotency_key": "abc"
            }),
        )
        .await
        .expect("dispatch");
    assert!(!resp.ok || resp.observed.as_deref() != Some("running"));
    if !resp.ok {
        assert!(
            resp.code.as_deref() == Some("unavailable")
                || resp.message.as_deref().map(|m| m.contains("not found")).unwrap_or(false),
            "unexpected failure: {:?}",
            resp
        );
    }
}
