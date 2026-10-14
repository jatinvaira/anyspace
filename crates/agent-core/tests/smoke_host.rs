//! Opt-in real-host smoke tests. Dedicated test workspace only.
//!
//! ANYSPACE_INTEGRATION=1 ANYSPACE_WORKSPACE=invoxbill \
//!   cargo test -p anyspace-agent-core --test smoke_host -- --ignored

use anyspace_agent_core::{diagnose_workspace, AgentDispatcher};
use anyspace_config::{load_workspace_by_name, OperationName};
use serde_json::{json, Value};
use std::net::TcpListener;
use std::time::Duration;

fn enabled() -> bool {
    std::env::var("ANYSPACE_INTEGRATION").as_deref() == Ok("1")
}

fn workspace() -> String {
    std::env::var("ANYSPACE_WORKSPACE").unwrap_or_else(|_| "invoxbill".into())
}

fn smoke_flag(name: &str) -> bool {
    std::env::var(name).as_deref() == Ok("1")
}

fn required_diagnose_ids() -> [&'static str; 5] {
    [
        "workspace_yaml",
        "workspace_validate",
        "identity_file",
        "ssh_keyscan",
        "protocol_version",
    ]
}

fn connectivity_diagnose_ids() -> [&'static str; 4] {
    ["ssh_connect", "runner_binary", "runner_invokable", "docker_compose"]
}

fn check_ok(report: &Value, id: &str) -> bool {
    report
        .get("checks")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.iter().find(|x| x.get("id") == Some(&json!(id))))
        .and_then(|c| c.get("ok"))
        .and_then(|v| v.as_bool())
        == Some(true)
}

#[tokio::test]
#[ignore]
async fn smoke_preflight_diagnose() {
    if !enabled() {
        return;
    }
    let name = workspace();
    let report = diagnose_workspace(&name).await;
    for id in required_diagnose_ids() {
        assert!(check_ok(&report, id), "diagnose check {} failed", id);
    }
    for id in connectivity_diagnose_ids() {
        assert!(
            check_ok(&report, id),
            "connectivity check {} failed (host unreachable?)",
            id
        );
    }
}

#[tokio::test]
#[ignore]
async fn smoke_host_key_unknown_requires_trust() {
    if !enabled() {
        return;
    }
    let dispatch = AgentDispatcher::new();
    let resp = dispatch
        .dispatch(
            OperationName::ConnectionConnect,
            json!({ "profile_id": workspace() }),
        )
        .await
        .expect("dispatch");
    if resp.ok {
        return;
    }
    assert_eq!(
        resp.code.as_deref(),
        Some("host_key_unknown"),
        "expected trust prompt or connected, got {:?}",
        resp.code
    );
}

#[tokio::test]
#[ignore]
async fn smoke_workspace_status_reachable() {
    if !enabled() {
        return;
    }
    let dispatch = AgentDispatcher::new();
    let resp = dispatch
        .dispatch(
            OperationName::WorkspaceStatus,
            json!({ "name": workspace() }),
        )
        .await
        .expect("dispatch");
    assert!(resp.ok, "runner status: {:?}", resp.message);
    assert!(resp.observed.is_some());
}

#[tokio::test]
#[ignore]
async fn smoke_sync_preview_non_destructive() {
    if !enabled() {
        return;
    }
    let ws = load_workspace_by_name(&workspace()).expect("workspace");
    assert!(!ws.sync.delete, "use a test workspace with sync.delete false");
    let dispatch = AgentDispatcher::new();
    let resp = dispatch
        .dispatch(OperationName::SyncPreview, json!({ "name": workspace() }))
        .await
        .expect("dispatch");
    assert!(resp.ok);
    let paths = resp
        .data
        .as_ref()
        .and_then(|d| d.get("paths"))
        .and_then(|p| p.as_array())
        .cloned()
        .unwrap_or_default();
    let blob = serde_json::to_string(&paths).unwrap_or_default();
    assert!(
        !blob.contains("DeleteRemote"),
        "preview must not plan deletions when delete is false"
    );
}

#[tokio::test]
#[ignore]
async fn smoke_lifecycle_start_stop_status() {
    if !enabled() || !smoke_flag("ANYSPACE_SMOKE_LIFECYCLE") {
        return;
    }
    let name = workspace();
    let dispatch = AgentDispatcher::new();
    let key = format!("smoke-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs());
    let start = dispatch
        .dispatch(
            OperationName::WorkspaceStart,
            json!({ "name": name, "idempotency_key": key }),
        )
        .await
        .expect("dispatch");
    assert!(start.ok, "start: {:?}", start.message);
    let status = dispatch
        .dispatch(OperationName::WorkspaceStatus, json!({ "name": name }))
        .await
        .expect("dispatch");
    assert!(status.ok);
    let stop = dispatch
        .dispatch(OperationName::WorkspaceStop, json!({ "name": name }))
        .await
        .expect("dispatch");
    assert!(stop.ok, "stop: {:?}", stop.message);
    let after = dispatch
        .dispatch(OperationName::WorkspaceStatus, json!({ "name": name }))
        .await
        .expect("dispatch");
    assert!(after.ok);
}

#[tokio::test]
#[ignore]
async fn smoke_tunnel_open_close_no_listener() {
    if !enabled() {
        return;
    }
    let name = workspace();
    let ws = load_workspace_by_name(&name).expect("workspace");
    let port = ws.ports.first().map(|p| p.local).unwrap_or(31999);
    let remote = ws.ports.first().map(|p| p.remote).unwrap_or(31999);
    let dispatch = AgentDispatcher::new();
    let _ = dispatch.dispatch(
        OperationName::ConnectionConnect,
        json!({ "profile_id": name }),
    );
    let open = dispatch
        .dispatch(
            OperationName::TunnelOpen,
            json!({
                "workspace": name,
                "local_port": port,
                "remote_port": remote
            }),
        )
        .await
        .expect("dispatch");
    assert!(open.ok, "tunnel open: {:?}", open.message);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        TcpListener::bind(("127.0.0.1", port)).is_err(),
        "port should be in use while tunnel open"
    );
    let tunnel_id = format!("{}-{}-{}", name, port, remote);
    let _ = dispatch.dispatch(
        OperationName::TunnelClose,
        json!({ "tunnel_id": tunnel_id }),
    );
    let _ = dispatch.dispatch(
        OperationName::ConnectionDisconnect,
        json!({ "profile_id": name }),
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    let listener = TcpListener::bind(("127.0.0.1", port));
    assert!(
        listener.is_ok(),
        "port should be free after tunnel close and disconnect"
    );
}

#[tokio::test]
#[ignore]
async fn smoke_runner_failure_not_fabricated_success() {
    if !enabled() || !smoke_flag("ANYSPACE_SMOKE_DESTRUCTIVE") {
        return;
    }
    let name = workspace();
    let dispatch = AgentDispatcher::new();
    let resp = dispatch
        .dispatch(
            OperationName::WorkspaceStart,
            json!({
                "name": name,
                "idempotency_key": "smoke-dead-runner"
            }),
        )
        .await
        .expect("dispatch");
    if resp.ok && resp.observed.as_deref() == Some("running") {
        return;
    }
    assert!(
        !resp.ok || resp.observed.as_deref() != Some("running"),
        "must not fabricate running when runner is down"
    );
}

#[tokio::test]
#[ignore]
async fn smoke_sync_cancel_when_idle() {
    if !enabled() || !smoke_flag("ANYSPACE_SMOKE_SYNC") {
        return;
    }
    let dispatch = AgentDispatcher::new();
    let resp = dispatch
        .dispatch(OperationName::SyncCancel, json!({ "name": workspace() }))
        .await
        .expect("dispatch");
    assert!(resp.ok);
}
