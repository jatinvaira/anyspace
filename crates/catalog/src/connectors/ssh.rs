use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

pub fn generate_ed25519_key(home_keys: &PathBuf) -> Result<Value, String> {
    fs::create_dir_all(home_keys).map_err(|e| e.to_string())?;
    let key_path = home_keys.join(format!("anyspace-{}.key", uuid_simple()));
    let pub_path = key_path.with_extension("pub");
    let out = std::process::Command::new("ssh-keygen")
        .args([
            "-t",
            "ed25519",
            "-f",
            key_path.to_str().unwrap_or("id"),
            "-N",
            "",
            "-q",
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
    }
    let pub_key = fs::read_to_string(&pub_path).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "public_key": pub_key.trim(),
        "private_key_path": key_path.to_string_lossy(),
        "note": "private key stored on disk with mode 0600; reference path in resource config"
    }))
}

pub fn import_key(home_keys: &PathBuf, pem: &str) -> Result<Value, String> {
    fs::create_dir_all(home_keys).map_err(|e| e.to_string())?;
    let key_path = home_keys.join(format!("imported-{}.key", uuid_simple()));
    fs::write(&key_path, pem).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
    }
    Ok(json!({
        "ok": true,
        "private_key_path": key_path.to_string_lossy()
    }))
}

fn uuid_simple() -> String {
    uuid::Uuid::new_v4().to_string()[..8].to_string()
}

pub fn host_health(config: &Value) -> Value {
    let host = config.get("host").and_then(|v| v.as_str()).unwrap_or("");
    let port = config.get("port").and_then(|v| v.as_u64()).unwrap_or(22) as u16;
    if host.is_empty() {
        return json!({ "ok": false, "state": "no_host" });
    }
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;
    let addr = format!("{}:{}", host, port);
    let parsed: SocketAddr = match addr.parse() {
        Ok(a) => a,
        Err(_) => return json!({ "ok": false, "state": "bad_address" }),
    };
    let ok = TcpStream::connect_timeout(&parsed, Duration::from_secs(2)).is_ok();
    json!({ "ok": ok, "state": if ok { "reachable" } else { "unreachable" } })
}
