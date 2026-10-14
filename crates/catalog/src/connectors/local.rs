use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub fn list_block_devices() -> Value {
    let out = std::process::Command::new("lsblk")
        .args(["-J", "-o", "NAME,SIZE,TYPE,MOUNTPOINT"])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            serde_json::from_str(&text).unwrap_or_else(|_| json!({ "blockdevices": [] }))
        }
        _ => json!({ "blockdevices": [], "status": "lsblk_unavailable" }),
    }
}

pub fn folder_health(path: &str) -> Value {
    let p = Path::new(path);
    if !p.exists() {
        return json!({ "ok": false, "state": "missing" });
    }
    if !p.is_dir() {
        return json!({ "ok": false, "state": "not_a_directory" });
    }
    match fs::metadata(p) {
        Ok(_) => json!({ "ok": true, "state": "ready" }),
        Err(_) => json!({ "ok": false, "state": "permission_denied" }),
    }
}

pub fn mount_partition(device: &str, mount_point: &str) -> Result<Value, String> {
    if device.contains("..") || mount_point.contains("..") {
        return Err("outside_root".into());
    }
    let out = std::process::Command::new("udisksctl")
        .args(["mount", "-b", device])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(json!({ "ok": true, "device": device, "mount_point": mount_point }))
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err.trim().to_string())
    }
}

pub fn unmount_device(device: &str) -> Result<Value, String> {
    let out = std::process::Command::new("udisksctl")
        .args(["unmount", "-b", device])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(json!({ "ok": true }))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}
