use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use anyspace_config::{OperationName, ProtocolRequest, ProtocolResponse, PROTOCOL_VERSION};
use serde_json::{json, Value};

use crate::compose::{
    ensure_under_root, is_valid_service, observed_from_ps, run_compose, workspace_root,
};

static IDEM: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn handle_request(req: &ProtocolRequest) -> ProtocolResponse {
    if req.version != PROTOCOL_VERSION {
        return ProtocolResponse::error(
            &req.request_id,
            "protocol_version",
            "unsupported version",
        );
    }
    let op = OperationName::parse(&req.operation);
    let op = match op {
        Some(o) => o,
        None => {
            return ProtocolResponse::error(
                &req.request_id,
                "unknown_operation",
                "operation not allowed",
            );
        }
    };

    match op {
        OperationName::WorkspaceStatus => {
            let name = req.input.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let observed = observed_from_ps(name);
            ProtocolResponse::success(
                &req.request_id,
                op.as_str(),
                None,
                Some(observed),
                Some(json!({ "name": name, "services": service_health_json(name) })),
            )
        }
        OperationName::WorkspaceStart => {
            let name = req.input.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let key = req
                .input
                .get("idempotency_key")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            {
                let mut idem = IDEM.lock().unwrap();
                if let Some(prev) = idem.get(name) {
                    if prev == key {
                        let observed = observed_from_ps(name);
                        return ProtocolResponse::success(
                            &req.request_id,
                            op.as_str(),
                            Some(key.to_string()),
                            Some(observed),
                            None,
                        );
                    }
                }
            }
            if run_compose(name, &["up", "-d"]).map(|o| o.status.success()).unwrap_or(false) {
                if !key.is_empty() {
                    let mut idem = IDEM.lock().unwrap();
                    idem.insert(name.to_string(), key.to_string());
                }
                let observed = observed_from_ps(name);
                ProtocolResponse::success(
                    &req.request_id,
                    op.as_str(),
                    Some(key.to_string()),
                    Some(observed),
                    None,
                )
            } else {
                ProtocolResponse::error(&req.request_id, "unavailable", "compose up failed")
            }
        }
        OperationName::WorkspaceRestart => {
            let name = req.input.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let service = req
                .input
                .get("service")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let parts = if service.is_empty() {
                vec!["restart"]
            } else if is_valid_service(service) {
                vec!["restart", service]
            } else {
                return ProtocolResponse::error(&req.request_id, "denied", "invalid service name");
            };
            let ok = run_compose(name, &parts)
                .map(|o| o.status.success())
                .unwrap_or(false);
            if !ok {
                return ProtocolResponse::error(&req.request_id, "unavailable", "compose restart failed");
            }
            let observed = observed_from_ps(name);
            ProtocolResponse::success(
                &req.request_id,
                op.as_str(),
                None,
                Some(observed),
                Some(service_health_json(name)),
            )
        }
        OperationName::WorkspaceStop => {
            let name = req.input.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let ok = run_compose(name, &["stop"])
                .map(|o| o.status.success())
                .unwrap_or(false);
            if !ok {
                return ProtocolResponse::error(&req.request_id, "unavailable", "compose stop failed");
            }
            let observed = observed_from_ps(name);
            ProtocolResponse::success(
                &req.request_id,
                op.as_str(),
                None,
                Some(observed),
                None,
            )
        }
        OperationName::WorkspaceLogs => {
            let name = req.input.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let service = req
                .input
                .get("service")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !service.is_empty() && !is_valid_service(service) {
                return ProtocolResponse::error(&req.request_id, "denied", "invalid service name");
            }
            let parts = if service.is_empty() {
                vec!["logs", "--tail", "100"]
            } else {
                vec!["logs", "--tail", "100", service]
            };
            let out = run_compose(name, &parts);
            let logs = out
                .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                .unwrap_or_default();
            ProtocolResponse::success(
                &req.request_id,
                op.as_str(),
                None,
                None,
                Some(json!({ "logs": logs })),
            )
        }
        OperationName::TelemetrySample => {
            ProtocolResponse::success(
                &req.request_id,
                op.as_str(),
                None,
                None,
                Some(crate::telemetry::sample_json()),
            )
        }
        OperationName::SyncPreview => ProtocolResponse::error(
            &req.request_id,
            "denied",
            "sync.preview runs on agent",
        ),
        OperationName::SyncRemoteManifest => sync_remote_manifest(&req.request_id, op, &req.input),
        OperationName::SyncPush | OperationName::SyncCancel => ProtocolResponse::error(
            &req.request_id,
            "denied",
            "sync push runs on agent",
        ),
        OperationName::FileList => file_list(&req.request_id, op, &req.input),
        OperationName::WorkspaceRemove => {
            let token = req.input.get("confirm_token").and_then(|v| v.as_str());
            if token != Some("CONFIRM") {
                return ProtocolResponse::error(&req.request_id, "denied", "confirm required");
            }
            ProtocolResponse::success(
                &req.request_id,
                op.as_str(),
                None,
                Some("removed".to_string()),
                None,
            )
        }
        _ => ProtocolResponse::error(
            &req.request_id,
            "denied",
            "operation not implemented on runner",
        ),
    }
}

fn sync_remote_manifest(request_id: &str, op: OperationName, input: &Value) -> ProtocolResponse {
    let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let root = workspace_root(name).unwrap_or_default();
    let mut entries = Vec::new();
    if root.exists() {
        walk_remote(&root, &root, &mut entries);
    }
    ProtocolResponse::success(
        request_id,
        op.as_str(),
        None,
        None,
        Some(json!({ "entries": entries })),
    )
}

fn walk_remote(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<Value>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let path = e.path();
            let rel = path.strip_prefix(root).unwrap_or(&path);
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                walk_remote(root, &path, out);
            } else if let Ok(meta) = e.metadata() {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                out.push(json!({
                    "relative": rel.to_string_lossy(),
                    "size": meta.len(),
                    "modified_ms": modified
                }));
            }
        }
    }
}

fn service_health_json(name: &str) -> Value {
    crate::health::service_port_checks(name)
}

fn file_list(request_id: &str, op: OperationName, input: &Value) -> ProtocolResponse {
    let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let rel = input
        .get("relative_path")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let root = workspace_root(name).unwrap_or_default();
    let path = root.join(rel);
    match ensure_under_root(&root, &std::path::Path::new(rel)) {
        Ok(_p) => {
            let entries = std::fs::read_dir(&path)
                .map(|rd| {
                    rd.filter_map(|e| e.ok())
                        .map(|e| {
                            json!({
                                "name": e.file_name(),
                                "is_dir": e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                            })
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            ProtocolResponse::success(
                request_id,
                op.as_str(),
                None,
                None,
                Some(json!({ "entries": entries })),
            )
        }
        Err(_) => ProtocolResponse::error(request_id, "outside_root", "path outside workspace"),
    }
}
