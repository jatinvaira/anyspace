use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

/// Fetch host key lines via ssh-keyscan. Does not connect an interactive session.
pub fn scan_host_keys(host: &str, port: u16) -> Result<String, String> {
    let output = Command::new("ssh-keyscan")
        .args(["-p", &port.to_string(), "-H", host])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() && output.stdout.is_empty() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn fingerprint_from_keyscan(keyscan_output: &str) -> Result<String, String> {
    let mut child = Command::new("ssh-keygen")
        .args(["-lf", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    {
        let stdin = child.stdin.as_mut().ok_or("stdin")?;
        stdin
            .write_all(keyscan_output.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }
    let line = String::from_utf8_lossy(&output.stdout);
    let fp = line
        .lines()
        .next()
        .ok_or("no fingerprint")?
        .split_whitespace()
        .nth(1)
        .ok_or("bad fingerprint line")?;
    Ok(fp.to_string())
}

pub fn host_is_trusted(known_hosts: &Path, host: &str, port: u16) -> bool {
    let marker = format!("[{}]:{}", host, port);
    let plain = host;
    let content = fs::read_to_string(known_hosts).unwrap_or_default();
    content.lines().any(|l| {
        !l.trim().is_empty()
            && !l.starts_with('#')
            && (l.contains(&marker) || l.starts_with(plain))
    })
}

pub fn append_trusted_line(known_hosts: &Path, lines: &str) -> Result<(), String> {
    if let Some(parent) = known_hosts.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(known_hosts)
        .map_err(|e| e.to_string())?;
    file.write_all(lines.as_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(b"\n").map_err(|e| e.to_string())?;
    Ok(())
}

/// Returns `host_key_changed` when ssh-keygen -F finds a different key than keyscan.
pub fn detect_host_key_mismatch(
    known_hosts: &Path,
    host: &str,
    port: u16,
    fresh_keyscan: &str,
) -> bool {
    if !known_hosts.exists() {
        return false;
    }
    let lookup = Command::new("ssh-keygen")
        .args(["-F", &format!("[{}]:{}", host, port), "-f"])
        .arg(known_hosts)
        .output();
    let lookup = match lookup {
        Ok(o) => o,
        Err(_) => return false,
    };
    if !lookup.status.success() {
        return false;
    }
    let stored = String::from_utf8_lossy(&lookup.stdout);
    let fresh_fp = fingerprint_from_keyscan(fresh_keyscan).unwrap_or_default();
    if fresh_fp.is_empty() {
        return false;
    }
    stored.lines().any(|l| l.contains("SHA256:") && !l.contains(&fresh_fp))
}
