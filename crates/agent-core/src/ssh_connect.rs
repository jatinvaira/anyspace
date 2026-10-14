use anyspace_config::known_hosts_path;
use anyspace_connection_ssh::{
    append_trusted_line, detect_host_key_mismatch, fingerprint_from_keyscan, host_is_trusted,
    scan_host_keys, SshProfile, SshSession,
};
use serde_json::{json, Value};

pub struct ConnectResult {
    pub ok: bool,
    pub code: Option<String>,
    pub message: Option<String>,
    pub data: Option<Value>,
}

pub async fn connect_with_host_keys(
    profile: &SshProfile,
    accept_host_key_line: Option<&str>,
) -> ConnectResult {
    let kh = known_hosts_path();
    let keyscan = scan_host_keys(&profile.host, profile.port);
    let keyscan = match keyscan {
        Ok(k) => k,
        Err(e) => {
            return ConnectResult {
                ok: false,
                code: Some("unavailable".into()),
                message: Some(e),
                data: None,
            };
        }
    };

    if host_is_trusted(&kh, &profile.host, profile.port) {
        if detect_host_key_mismatch(&kh, &profile.host, profile.port, &keyscan) {
            return ConnectResult {
                ok: false,
                code: Some("host_key_changed".into()),
                message: Some("host key changed".into()),
                data: None,
            };
        }
    } else if let Some(line) = accept_host_key_line {
        if !keyscan_line_matches_host(line, &profile.host, profile.port) {
            return ConnectResult {
                ok: false,
                code: Some("denied".into()),
                message: Some("key line does not match host and port".into()),
                data: None,
            };
        }
        if !keyscan.contains(line.trim()) && !keyscan.lines().any(|l| l.trim() == line.trim()) {
            return ConnectResult {
                ok: false,
                code: Some("denied".into()),
                message: Some("key line not from current keyscan".into()),
                data: None,
            };
        }
        if let Err(e) = append_trusted_line(&kh, line) {
            return ConnectResult {
                ok: false,
                code: Some("denied".into()),
                message: Some(e),
                data: None,
            };
        }
    } else {
        let fp = fingerprint_from_keyscan(&keyscan).unwrap_or_default();
        return ConnectResult {
            ok: false,
            code: Some("host_key_unknown".into()),
            message: Some("trust required".into()),
            data: Some(json!({
                "fingerprint": fp,
                "keyscan": keyscan.trim(),
                "host": profile.host,
                "port": profile.port
            })),
        };
    }

    let session = SshSession::new(profile.clone());
    match session.test().await {
        Ok(()) => ConnectResult {
            ok: true,
            code: None,
            message: None,
            data: Some(json!({ "state": "connected" })),
        },
        Err(e) => {
            let code = if e.contains("HOST KEY") || e.contains("host key") {
                "host_key_changed"
            } else {
                "auth_failed"
            };
            ConnectResult {
                ok: false,
                code: Some(code.into()),
                message: Some(e),
                data: None,
            }
        }
    }
}

fn keyscan_line_matches_host(line: &str, host: &str, port: u16) -> bool {
    let bracketed = format!("[{}]:{}", host, port);
    line.contains(&bracketed) || (port == 22 && line.contains(host))
}
