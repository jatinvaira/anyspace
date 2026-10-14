use anyspace_config::{load_workspace_by_name, validate_workspace, PROTOCOL_VERSION};
use anyspace_connection_ssh::{host_is_trusted, scan_host_keys, SshProfile, SshSession};
use serde_json::{json, Value};
use std::path::Path;

use crate::profile::load_ssh_profile;

pub async fn diagnose_workspace(name: &str) -> Value {
    let mut checks: Vec<Value> = Vec::new();

    let ws = match load_workspace_by_name(name) {
        Ok(w) => {
            checks.push(json!({ "id": "workspace_yaml", "ok": true }));
            w
        }
        Err(e) => {
            checks.push(json!({
                "id": "workspace_yaml",
                "ok": false,
                "message": e.to_string()
            }));
            return json!({ "workspace": name, "ok": false, "checks": checks });
        }
    };

    if let Err(e) = validate_workspace(&ws) {
        checks.push(json!({
            "id": "workspace_validate",
            "ok": false,
            "message": e.to_string()
        }));
    } else {
        checks.push(json!({ "id": "workspace_validate", "ok": true }));
    }

    let id_path = shellexpand_tilde(&ws.connection.identity_file);
    checks.push(json!({
        "id": "identity_file",
        "ok": Path::new(&id_path).exists(),
        "path": id_path
    }));

    let kh = anyspace_config::known_hosts_path();
    let trusted = host_is_trusted(&kh, &ws.connection.host, ws.connection.port);
    checks.push(json!({
        "id": "host_key_trusted",
        "ok": trusted,
        "host": ws.connection.host,
        "port": ws.connection.port
    }));

    let keyscan = scan_host_keys(&ws.connection.host, ws.connection.port);
    checks.push(match keyscan {
        Ok(_) => json!({ "id": "ssh_keyscan", "ok": true }),
        Err(e) => json!({ "id": "ssh_keyscan", "ok": false, "message": e }),
    });

    let profile = match load_ssh_profile(name) {
        Ok(p) => p,
        Err(e) => {
            checks.push(json!({
                "id": "ssh_profile",
                "ok": false,
                "message": e
            }));
            return summarize(name, checks);
        }
    };

    let session = SshSession::new(profile.clone());
    checks.push(match session.test().await {
        Ok(()) => json!({ "id": "ssh_connect", "ok": true }),
        Err(e) => json!({ "id": "ssh_connect", "ok": false, "message": e }),
    });

    checks.push(run_remote_probe(&profile, "command -v anyspace-runner", "runner_binary").await);
    checks.push(
        run_remote_probe(
            &profile,
            "anyspace-runner --version 2>/dev/null || echo ok",
            "runner_invokable",
        )
        .await,
    );
    checks.push(run_remote_probe(&profile, "docker compose version", "docker_compose").await);

    checks.push(json!({
        "id": "protocol_version",
        "ok": true,
        "version": PROTOCOL_VERSION
    }));

    summarize(name, checks)
}

fn summarize(name: &str, checks: Vec<Value>) -> Value {
    let ok = checks.iter().all(|c| c.get("ok").and_then(|v| v.as_bool()) != Some(false));
    json!({
        "workspace": name,
        "ok": ok,
        "checks": checks
    })
}

async fn run_remote_probe(profile: &SshProfile, cmd: &str, id: &str) -> Value {
    let args = profile.build_ssh_args(Some(cmd));
    let output = tokio::process::Command::new(&args[0])
        .args(&args[1..])
        .output()
        .await;
    match output {
        Ok(o) if o.status.success() => json!({ "id": id, "ok": true }),
        Ok(o) => json!({
            "id": id,
            "ok": false,
            "message": String::from_utf8_lossy(&o.stderr)
        }),
        Err(e) => json!({ "id": id, "ok": false, "message": e.to_string() }),
    }
}

fn shellexpand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        let home = std::env::var("HOME").unwrap_or_default();
        return format!("{}/{}", home.trim_end_matches('/'), path.trim_start_matches("~/"));
    }
    path.to_string()
}
