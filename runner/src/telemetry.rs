use std::fs;

use serde_json::json;

pub fn sample_json() -> serde_json::Value {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let cpu = cpu_percent();
    let memory = memory_percent();
    let disk = disk_percent();
    let (rx, tx) = network_kbps();
    if cpu.is_none() && memory.is_none() {
        return json!({
            "status": "unavailable",
            "timestamp_ms": ts
        });
    }
    json!({
        "cpu_percent": cpu.unwrap_or(0.0),
        "memory_percent": memory.unwrap_or(0.0),
        "disk_percent": disk.unwrap_or(0.0),
        "network_rx_kbps": rx,
        "network_tx_kbps": tx,
        "timestamp_ms": ts,
        "status": "ok"
    })
}

fn cpu_percent() -> Option<f64> {
    let load = fs::read_to_string("/proc/loadavg").ok()?;
    load
        .split_whitespace()
        .next()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|l| (l * 10.0).min(100.0))
}

fn memory_percent() -> Option<f64> {
    let meminfo = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = 0u64;
    let mut available = 0u64;
    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            total = parse_kb(line)?;
        } else if line.starts_with("MemAvailable:") {
            available = parse_kb(line)?;
        }
    }
    if total == 0 {
        return None;
    }
    Some(((total - available) as f64 / total as f64) * 100.0)
}

fn disk_percent() -> Option<f64> {
    let out = std::process::Command::new("df")
        .args(["-P", "/"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().nth(1)?;
    let pct = line.split_whitespace().nth(4)?;
    pct.trim_end_matches('%').parse().ok()
}

fn network_kbps() -> (f64, f64) {
    let netdev = fs::read_to_string("/proc/net/dev").unwrap_or_default();
    let mut rx = 0u64;
    let mut tx = 0u64;
    for line in netdev.lines().skip(2) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 10 {
            continue;
        }
        if let Ok(r) = parts[1].parse::<u64>() {
            rx += r;
        }
        if let Ok(t) = parts[9].parse::<u64>() {
            tx += t;
        }
    }
    (rx as f64 / 1024.0, tx as f64 / 1024.0)
}

fn parse_kb(line: &str) -> Option<u64> {
    line.split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
}
