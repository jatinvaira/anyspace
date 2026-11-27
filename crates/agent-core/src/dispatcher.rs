use anyspace_config::{validate_template_start, OperationName, ProtocolResponse, WorkspaceActionInput};
use anyspace_connection_ssh::{
    scp_from_remote, scp_to_remote, SshProfile, SshSession, TunnelManager,
};
use anyspace_file_transfer::{action_label, ExcludeMatcher, SyncPlanner, TransferAction};
use anyspace_telemetry::{is_stale, now_ms, RingBuffer, TelemetrySample};
use anyspace_workspace_client::{DesiredState, ObservedState, RunnerClient, WorkspaceReconcile};
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio::sync::Mutex;

use crate::connection_track::{ConnectionTrack, WantedTunnel};
use crate::events::{AgentEvent, EventBus};
use crate::idempotency::IdempotencyStore;
use crate::profile::{load_ssh_profile, load_workspace};
use crate::ssh_connect::connect_with_host_keys;
use crate::sync_preview_cache::SyncPreviewCache;
use crate::sync_push::rsync_push;

#[derive(Debug)]
pub enum DispatchError {
    Message(String),
}

impl std::fmt::Display for DispatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DispatchError::Message(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for DispatchError {}

pub struct AgentDispatcher {
    pub events: EventBus,
    pub track: ConnectionTrack,
    sessions: Mutex<HashMap<String, SshSession>>,
    tunnels: Mutex<TunnelManager>,
    telemetry: Mutex<RingBuffer>,
    telemetry_latest_ms: Mutex<u64>,
    reconcile: Mutex<WorkspaceReconcile>,
    idempotency: Mutex<IdempotencyStore>,
    runners: Mutex<HashMap<String, RunnerClient>>,
    preview_cache: SyncPreviewCache,
}

impl AgentDispatcher {
    pub fn new() -> Self {
        Self {
            events: EventBus::new(256),
            track: ConnectionTrack::new(),
            sessions: Mutex::new(HashMap::new()),
            tunnels: Mutex::new(TunnelManager::new()),
            telemetry: Mutex::new(RingBuffer::new(120)),
            telemetry_latest_ms: Mutex::new(0),
            reconcile: Mutex::new(WorkspaceReconcile::default()),
            idempotency: Mutex::new(IdempotencyStore::new()),
            runners: Mutex::new(HashMap::new()),
            preview_cache: SyncPreviewCache::new(),
        }
    }

    pub async fn dispatch(
        &self,
        operation: OperationName,
        input: Value,
    ) -> Result<ProtocolResponse, DispatchError> {
        match operation {
            OperationName::ConnectionConnect => {
                let workspace = input
                    .get("profile_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default");
                let accept = input
                    .get("accept_host_key_line")
                    .and_then(|v| v.as_str());
                let profile = load_ssh_profile(workspace).map_err(DispatchError::Message)?;
                let result = connect_with_host_keys(&profile, accept).await;
                if !result.ok {
                    return Ok(ProtocolResponse {
                        request_id: "local".into(),
                        ok: false,
                        operation: Some(operation.as_str().to_string()),
                        idempotency_key: None,
                        observed: None,
                        code: result.code,
                        message: result.message,
                        data: result.data,
                    });
                }
                self.track.set_desired_connected(workspace, true).await;
                let fp = self
                    .establish_session(workspace, profile)
                    .await
                    .map_err(DispatchError::Message)?;
                self.track.set_state(workspace, "connected").await;
                self.events.publish(AgentEvent::ConnectionState {
                    profile_id: workspace.to_string(),
                    state: "connected".to_string(),
                });
                if let Ok(ws) = load_workspace(workspace) {
                    for port in &ws.ports {
                        let tunnel_id = format!("{}-{}-{}", workspace, port.local, port.remote);
                        let profile = load_ssh_profile(workspace).map_err(DispatchError::Message)?;
                        let mut tunnels = self.tunnels.lock().await;
                        if let Ok(handle) = tunnels
                            .open(&profile, &tunnel_id, port.local, port.remote)
                            .await
                        {
                            self.track
                                .remember_tunnel(WantedTunnel {
                                    workspace: workspace.to_string(),
                                    local_port: port.local,
                                    remote_port: port.remote,
                                })
                                .await;
                            self.events.publish(AgentEvent::TunnelChanged {
                                tunnel_id: handle.id,
                                open: true,
                            });
                        }
                    }
                }
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    Some("connected".to_string()),
                    Some(json!({ "fingerprint": fp })),
                ))
            }
            OperationName::ConnectionDisconnect => {
                let workspace = input
                    .get("profile_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default");
                self.track.set_desired_connected(workspace, false).await;
                let mut tunnels = self.tunnels.lock().await;
                tunnels.close_all().await;
                let mut sessions = self.sessions.lock().await;
                if let Some(s) = sessions.get_mut(workspace) {
                    s.disconnect().await.map_err(DispatchError::Message)?;
                }
                sessions.remove(workspace);
                self.runners.lock().await.remove(workspace);
                self.track.set_state(workspace, "disconnected").await;
                self.events.publish(AgentEvent::ConnectionState {
                    profile_id: workspace.to_string(),
                    state: "disconnected".to_string(),
                });
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    Some("disconnected".to_string()),
                    None,
                ))
            }
            OperationName::ConnectionTest => {
                let workspace = input
                    .get("profile_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default");
                let profile = load_ssh_profile(workspace).map_err(DispatchError::Message)?;
                let session = SshSession::new(profile);
                match session.test().await {
                    Ok(()) => Ok(ProtocolResponse::success(
                        "local",
                        operation.as_str(),
                        None,
                        Some("ok".to_string()),
                        None,
                    )),
                    Err(e) => Ok(ProtocolResponse::error("local", "unavailable", &e)),
                }
            }
            OperationName::TunnelOpen => {
                let workspace = input
                    .get("workspace")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default");
                let local = input.get("local_port").and_then(|v| v.as_u64()).unwrap_or(3000) as u16;
                let remote = input.get("remote_port").and_then(|v| v.as_u64()).unwrap_or(13000) as u16;
                let profile = load_ssh_profile(workspace).map_err(DispatchError::Message)?;
                let tunnel_id = format!("{}-{}-{}", workspace, local, remote);
                let mut tunnels = self.tunnels.lock().await;
                let handle = tunnels
                    .open(&profile, &tunnel_id, local, remote)
                    .await
                    .map_err(DispatchError::Message)?;
                self.track
                    .remember_tunnel(WantedTunnel {
                        workspace: workspace.to_string(),
                        local_port: local,
                        remote_port: remote,
                    })
                    .await;
                self.events.publish(AgentEvent::TunnelChanged {
                    tunnel_id: handle.id.clone(),
                    open: true,
                });
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!(handle)),
                ))
            }
            OperationName::TunnelClose => {
                let tunnel_id = input
                    .get("tunnel_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if let Some((ws, local, remote)) = parse_tunnel_id(tunnel_id) {
                    self.track.forget_tunnel(&ws, local, remote).await;
                }
                let mut tunnels = self.tunnels.lock().await;
                tunnels
                    .close(tunnel_id)
                    .await
                    .map_err(DispatchError::Message)?;
                self.events.publish(AgentEvent::TunnelChanged {
                    tunnel_id: tunnel_id.to_string(),
                    open: false,
                });
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    None,
                ))
            }
            OperationName::TelemetrySample => {
                let workspace = input
                    .get("profile_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default");
                let resp = self
                    .runner_call(workspace, OperationName::TelemetrySample, json!({}))
                    .await?;
                if !resp.ok {
                    return Ok(ProtocolResponse::success(
                        "local",
                        operation.as_str(),
                        None,
                        Some("unavailable".to_string()),
                        Some(json!({ "status": "unavailable" })),
                    ));
                }
                let data = resp.data.clone().unwrap_or(json!({}));
                if data.get("status").and_then(|v| v.as_str()) == Some("unavailable") {
                    return Ok(ProtocolResponse::success(
                        "local",
                        operation.as_str(),
                        None,
                        Some("unavailable".to_string()),
                        Some(data),
                    ));
                }
                let sample: TelemetrySample = serde_json::from_value(data.clone())
                    .unwrap_or(TelemetrySample {
                        cpu_percent: 0.0,
                        memory_percent: 0.0,
                        disk_percent: 0.0,
                        network_rx_kbps: 0.0,
                        network_tx_kbps: 0.0,
                        timestamp_ms: now_ms(),
                    });
                let now = now_ms();
                if is_stale(&sample, now, 2000) {
                    return Ok(ProtocolResponse::success(
                        "local",
                        operation.as_str(),
                        None,
                        Some("unavailable".to_string()),
                        Some(json!({ "status": "unavailable" })),
                    ));
                }
                {
                    let mut latest = self.telemetry_latest_ms.lock().await;
                    if sample.timestamp_ms >= *latest {
                        *latest = sample.timestamp_ms;
                        let mut ring = self.telemetry.lock().await;
                        ring.push(sample.clone());
                    }
                }
                self.events.publish(AgentEvent::TelemetrySample {
                    profile_id: workspace.to_string(),
                    data: json!(sample),
                });
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!(sample)),
                ))
            }
            OperationName::WorkspaceStart => {
                let action: WorkspaceActionInput =
                    serde_json::from_value(input).map_err(|e| DispatchError::Message(e.to_string()))?;
                let key = action
                    .idempotency_key
                    .clone()
                    .unwrap_or_else(|| RunnerClient::new_request_id());
                {
                    let idem = self.idempotency.lock().await;
                    if let Some(obs) = idem.get_confirmed(&key) {
                        return Ok(ProtocolResponse::success(
                            "local",
                            operation.as_str(),
                            Some(key),
                            Some(obs.to_string()),
                            None,
                        ));
                    }
                }
                let ws = match load_workspace(&action.name) {
                    Ok(w) => w,
                    Err(e) => {
                        return Ok(ProtocolResponse::error("local", "unavailable", &e));
                    }
                };
                if let Err(e) = validate_template_start(&ws) {
                    return Ok(ProtocolResponse::error("local", "denied", &e));
                }
                let rt = runtime_json(&action.name);
                let mut rec = self.reconcile.lock().await;
                rec.set_desired(&action.name, DesiredState::Running);
                let observed = self
                    .runner_call(
                        &action.name,
                        OperationName::WorkspaceStart,
                        json!({ "name": action.name, "idempotency_key": key, "runtime": rt }),
                    )
                    .await?;
                if !observed.ok {
                    rec.mark_unknown(&action.name);
                    {
                        let mut idem = self.idempotency.lock().await;
                        idem.invalidate(&key);
                    }
                    return Ok(observed);
                }
                let status = self
                    .runner_call(
                        &action.name,
                        OperationName::WorkspaceStatus,
                        json!({ "name": action.name, "runtime": rt }),
                    )
                    .await?;
                let obs = status
                    .observed
                    .clone()
                    .unwrap_or_else(|| "unknown".to_string());
                rec.apply_observed(&action.name, parse_observed(&obs));
                {
                    let mut idem = self.idempotency.lock().await;
                    if obs == "running" {
                        idem.confirm(&key, obs.clone(), 60_000);
                    } else {
                        idem.invalidate(&key);
                    }
                }
                self.events.publish(AgentEvent::WorkspaceObserved {
                    name: action.name.clone(),
                    observed: obs.clone(),
                });
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    Some(key),
                    Some(obs),
                    None,
                ))
            }
            OperationName::WorkspaceStop => {
                let action: WorkspaceActionInput =
                    serde_json::from_value(input).map_err(|e| DispatchError::Message(e.to_string()))?;
                let rt = runtime_json(&action.name);
                let mut rec = self.reconcile.lock().await;
                rec.set_desired(&action.name, DesiredState::Stopped);
                let observed = self
                    .runner_call(
                        &action.name,
                        OperationName::WorkspaceStop,
                        json!({ "name": action.name, "runtime": rt }),
                    )
                    .await?;
                if !observed.ok {
                    rec.mark_unknown(&action.name);
                    return Ok(observed);
                }
                let status = self
                    .runner_call(
                        &action.name,
                        OperationName::WorkspaceStatus,
                        json!({ "name": action.name, "runtime": rt }),
                    )
                    .await?;
                let obs = status
                    .observed
                    .clone()
                    .unwrap_or_else(|| "unknown".to_string());
                rec.apply_observed(&action.name, parse_observed(&obs));
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    action.idempotency_key,
                    Some(obs),
                    None,
                ))
            }
            OperationName::WorkspaceStatus => {
                let name = input
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default");
                let rt = runtime_json(name);
                let status = self
                    .runner_call(name, OperationName::WorkspaceStatus, json!({ "name": name, "runtime": rt }))
                    .await?;
                let obs = status
                    .observed
                    .clone()
                    .unwrap_or_else(|| "unknown".to_string());
                {
                    let mut rec = self.reconcile.lock().await;
                    rec.apply_observed(name, parse_observed(&obs));
                }
                let rec = self.reconcile.lock().await;
                let services = status.data.clone();
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    Some(obs),
                    Some(json!({
                        "desired": rec.desired(name),
                        "pending": rec.is_pending(name),
                        "services": services.and_then(|d| d.get("services").cloned()),
                    })),
                ))
            }
            OperationName::SyncPreview => {
                let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("default");
                let ws = load_workspace(name).map_err(DispatchError::Message)?;
                let excludes = ExcludeMatcher::from_patterns(&ws.sync.exclude)
                    .map_err(|e| DispatchError::Message(e.to_string()))?;
                let local = SyncPlanner::scan_local(std::path::Path::new(&ws.source.path), &excludes);
                let remote_resp = self
                    .runner_call(
                        name,
                        OperationName::SyncRemoteManifest,
                        json!({ "name": name }),
                    )
                    .await?;
                let remote_map = remote_manifest_map(remote_resp.data);
                let plan = SyncPlanner::new(ws.sync.delete).plan(&local, &remote_map);
                let mut conflicts = Vec::new();
                let mut had_deletions = false;
                let paths = plan
                    .actions
                    .iter()
                    .map(|(p, a)| {
                        if *a == TransferAction::SkipRemoteNewer {
                            conflicts.push(p.clone());
                        }
                        if *a == TransferAction::DeleteRemote {
                            had_deletions = true;
                        }
                        json!({
                            "path": p,
                            "action": action_label(a),
                            "reason": action_label(a)
                        })
                    })
                    .collect::<Vec<_>>();
                self.preview_cache.store(name, had_deletions).await;
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!({
                        "paths": paths,
                        "destructive": ws.sync.delete,
                        "conflicts": conflicts,
                        "had_deletions": had_deletions
                    })),
                ))
            }
            OperationName::SyncPush => {
                let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("default");
                let ws = load_workspace(name).map_err(DispatchError::Message)?;
                let delete_confirmed = input
                    .get("delete_confirmed")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if ws.sync.delete && delete_confirmed {
                    let allowed = self.preview_cache.delete_confirmed_allowed(name).await;
                    if !allowed {
                        return Ok(ProtocolResponse::error(
                            "local",
                            "denied",
                            "run preview listing deletions before delete_confirmed push",
                        ));
                    }
                }
                let profile = load_ssh_profile(name).map_err(DispatchError::Message)?;
                let remote = format!(
                    "{}@{}:~/anyspace/{}/",
                    profile.user, profile.host, name
                );
                let transferred = rsync_push(
                    &profile,
                    &ws.source.path,
                    &remote,
                    ws.sync.delete,
                    delete_confirmed,
                    name,
                    &self.events,
                )
                .await
                .map_err(DispatchError::Message)?;
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!({ "transferred": transferred })),
                ))
            }
            OperationName::SyncCancel => {
                let last = crate::sync_push::cancel_rsync().await;
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!({ "cancelled": true, "last_completed_path": last })),
                ))
            }
            OperationName::FileList | OperationName::WorkspaceLogs | OperationName::WorkspaceRestart => {
                let name = input
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default")
                    .to_string();
                let mut payload = input;
                if operation != OperationName::FileList {
                    if let Some(obj) = payload.as_object_mut() {
                        obj.insert("runtime".into(), runtime_json(&name));
                    }
                }
                self.runner_call(&name, operation, payload).await
            }
            OperationName::FileGet => {
                let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("default");
                let rel = input
                    .get("relative_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let profile = load_ssh_profile(name).map_err(DispatchError::Message)?;
                let tmp = std::env::temp_dir().join(format!(
                    "anyspace-{}-{}",
                    name,
                    uuid::Uuid::new_v4()
                ));
                scp_from_remote(&profile, name, rel, &tmp)
                    .await
                    .map_err(DispatchError::Message)?;
                let bytes = std::fs::read(&tmp).map_err(|e| DispatchError::Message(e.to_string()))?;
                let _ = std::fs::remove_file(&tmp);
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!({
                        "relative_path": rel,
                        "size": bytes.len(),
                        "content_base64": base64_encode(&bytes)
                    })),
                ))
            }
            OperationName::FilePut => {
                let name = input.get("name").and_then(|v| v.as_str()).unwrap_or("default");
                let rel = input
                    .get("relative_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let content = input
                    .get("content_base64")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| DispatchError::Message("content_base64 required".into()))?;
                let bytes = base64_decode(content)
                    .map_err(|e| DispatchError::Message(e))?;
                let tmp = std::env::temp_dir().join(format!(
                    "anyspace-put-{}",
                    uuid::Uuid::new_v4()
                ));
                std::fs::write(&tmp, &bytes).map_err(|e| DispatchError::Message(e.to_string()))?;
                let profile = load_ssh_profile(name).map_err(DispatchError::Message)?;
                scp_to_remote(&profile, name, rel, &tmp)
                    .await
                    .map_err(DispatchError::Message)?;
                let _ = std::fs::remove_file(&tmp);
                Ok(ProtocolResponse::success(
                    "local",
                    operation.as_str(),
                    None,
                    None,
                    Some(json!({ "relative_path": rel, "size": bytes.len() })),
                ))
            }
            OperationName::WorkspaceRemove => {
                let action: WorkspaceActionInput =
                    serde_json::from_value(input.clone()).map_err(|e| DispatchError::Message(e.to_string()))?;
                if action.confirm_token.as_deref() != Some("CONFIRM") {
                    return Ok(ProtocolResponse::error(
                        "local",
                        "denied",
                        "confirm_token required",
                    ));
                }
                let resp = self.runner_call(&action.name, operation, input).await?;
                if resp.ok {
                    let mut tunnels = self.tunnels.lock().await;
                    tunnels.close_all().await;
                    self.runners.lock().await.remove(&action.name);
                    self.sessions.lock().await.remove(&action.name);
                    self.track.set_desired_connected(&action.name, false).await;
                }
                Ok(resp)
            }
            OperationName::SyncRemoteManifest => Err(DispatchError::Message(
                "sync.remote_manifest is runner-only".into(),
            )),
        }
    }

    async fn ensure_runner(&self, workspace: &str) -> Result<(), String> {
        let mut runners = self.runners.lock().await;
        if runners.contains_key(workspace) {
            return Ok(());
        }
        let profile = load_ssh_profile(workspace)?;
        let args = profile.build_ssh_args(None);
        let client = RunnerClient::spawn_via_ssh(&args, "anyspace-runner").await?;
        runners.insert(workspace.to_string(), client);
        Ok(())
    }

    async fn runner_call(
        &self,
        workspace: &str,
        operation: OperationName,
        input: Value,
    ) -> Result<ProtocolResponse, DispatchError> {
        if let Err(e) = self.ensure_runner(workspace).await {
            return Ok(ProtocolResponse::error("local", "unavailable", &e));
        }
        let mut runners = self.runners.lock().await;
        let client = runners
            .get_mut(workspace)
            .ok_or_else(|| DispatchError::Message("no runner".into()))?;
        let req_id = RunnerClient::new_request_id();
        match client.call(operation, input, &req_id, 5_000).await {
            Ok(resp) => {
                if !resp.ok && resp.code.is_none() {
                    Ok(ProtocolResponse::error("local", "unavailable", "malformed response"))
                } else {
                    Ok(resp)
                }
            }
            Err(e) => {
                if e == "timeout" {
                    let mut rec = self.reconcile.lock().await;
                    rec.mark_unknown(workspace);
                }
                Ok(ProtocolResponse::error("local", "unavailable", &e))
            }
        }
    }

    pub async fn is_session_active(&self, workspace: &str) -> bool {
        self.sessions.lock().await.contains_key(workspace)
    }

    pub async fn probe_connection(&self, workspace: &str) -> bool {
        let profile = match load_ssh_profile(workspace) {
            Ok(p) => p,
            Err(_) => return false,
        };
        SshSession::new(profile).test().await.is_ok()
    }

    pub async fn drop_profile_session(&self, workspace: &str) {
        let mut sessions = self.sessions.lock().await;
        if let Some(s) = sessions.get_mut(workspace) {
            let _ = s.disconnect().await;
        }
        sessions.remove(workspace);
        self.runners.lock().await.remove(workspace);
    }

    pub async fn establish_session(
        &self,
        workspace: &str,
        profile: SshProfile,
    ) -> Result<String, String> {
        let mut session = SshSession::new(profile);
        let fp = session.connect().await?;
        {
            let mut sessions = self.sessions.lock().await;
            sessions.insert(workspace.to_string(), session);
        }
        self.ensure_runner(workspace).await?;
        Ok(fp)
    }
}

fn parse_tunnel_id(tunnel_id: &str) -> Option<(String, u16, u16)> {
    let parts: Vec<&str> = tunnel_id.split('-').collect();
    if parts.len() < 3 {
        return None;
    }
    let local = parts[parts.len() - 2].parse().ok()?;
    let remote = parts[parts.len() - 1].parse().ok()?;
    let ws = parts[..parts.len() - 2].join("-");
    Some((ws, local, remote))
}

fn base64_encode(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .map_err(|e| e.to_string())
}

fn parse_observed(s: &str) -> ObservedState {
    match s {
        "running" => ObservedState::Running,
        "stopped" => ObservedState::Stopped,
        "starting" => ObservedState::Starting,
        "unhealthy" => ObservedState::Unhealthy,
        _ => ObservedState::Unknown,
    }
}

fn remote_manifest_map(data: Option<Value>) -> HashMap<String, anyspace_file_transfer::FileEntry> {
    let mut map = HashMap::new();
    if let Some(d) = data {
        if let Some(entries) = d.get("entries").and_then(|v| v.as_array()) {
            for e in entries {
                let rel = e.get("relative").and_then(|v| v.as_str()).unwrap_or("");
                map.insert(
                    rel.to_string(),
                    anyspace_file_transfer::FileEntry {
                        relative: rel.to_string(),
                        size: e.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                        modified_ms: e.get("modified_ms").and_then(|v| v.as_u64()).unwrap_or(0),
                    },
                );
            }
        }
    }
    map
}

fn runtime_json(name: &str) -> Value {
    if let Ok(ws) = load_workspace(name) {
        json!({
            "kind": ws.runtime.kind,
            "startCmd": ws.runtime.start_cmd,
            "stopCmd": ws.runtime.stop_cmd,
            "composeFile": ws.runtime.compose_file,
            "workdir": ws.runtime.workdir,
        })
    } else {
        json!({ "kind": "auto" })
    }
}
