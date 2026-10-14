use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::connection_track::ConnectionTrack;
use crate::diagnose::diagnose_workspace;

pub async fn build_diagnostics_bundle(
    workspace: &str,
    track: &ConnectionTrack,
) -> Value {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let diagnose = diagnose_workspace(workspace).await;
    let state = track.state(workspace).await.unwrap_or_else(|| "unknown".into());
    json!({
        "version": 1,
        "timestamp_secs": ts,
        "workspace": workspace,
        "connection_state": state,
        "agent_version": env!("CARGO_PKG_VERSION"),
        "diagnose": diagnose,
        "note": "secrets redacted; no private keys or env values"
    })
}
