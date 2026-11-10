use serde_json::{json, Value};

use crate::workspace::load_workspace_by_name;

/// Redacted workspace view for the desktop (no secrets).
pub fn workspace_public_config(name: &str) -> Result<Value, String> {
    let ws = load_workspace_by_name(name).map_err(|e| e.to_string())?;
    let ports = ws
        .ports
        .iter()
        .map(|p| json!({ "local": p.local, "remote": p.remote }))
        .collect::<Vec<_>>();
    Ok(json!({
        "name": ws.name,
        "source": {
            "kind": ws.source.kind,
            "path": ws.source.path,
        },
        "ports": ports,
        "sync": {
            "delete": ws.sync.delete,
            "exclude": ws.sync.exclude,
            "mode": ws.sync.mode,
        },
        "runtime": {
            "template": ws.runtime.template,
            "kind": ws.runtime.kind,
            "memory": ws.runtime.memory,
            "cpus": ws.runtime.cpus,
            "startCmd": ws.runtime.start_cmd,
            "stopCmd": ws.runtime.stop_cmd,
            "buildCmd": ws.runtime.build_cmd,
            "composeFile": ws.runtime.compose_file,
            "workdir": ws.runtime.workdir,
        },
        "connection": {
            "host": ws.connection.host,
            "port": ws.connection.port,
            "user": ws.connection.user,
            "identityFile": ws.connection.identity_file,
            "jumpHost": ws.connection.jump_host,
        }
    }))
}
