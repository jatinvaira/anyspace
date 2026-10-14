use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use serde_json::{json, Value};

use crate::compose::run_compose;

pub fn service_port_checks(workspace: &str) -> Value {
    let out = run_compose(workspace, &["ps", "--format", "{{.Name}}\t{{.State}}\t{{.Ports}}"]);
    match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            let checks: Vec<Value> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|line| {
                    let parts: Vec<&str> = line.split('\t').collect();
                    let name = parts.first().unwrap_or(&"").to_string();
                    let state = parts.get(1).unwrap_or(&"unknown");
                    let ports = parts.get(2).unwrap_or(&"");
                    let host_port = parse_host_port(ports);
                    let tcp_ok = host_port.map(tcp_reachable).unwrap_or(false);
                    json!({
                        "name": name,
                        "state": state,
                        "port": host_port,
                        "ok": *state == "running" && (host_port.is_none() || tcp_ok)
                    })
                })
                .collect();
            json!({ "checks": checks })
        }
        _ => json!({ "checks": [], "status": "unavailable" }),
    }
}

fn parse_host_port(ports_field: &str) -> Option<u16> {
    for segment in ports_field.split(',') {
        if let Some(idx) = segment.find("127.0.0.1:") {
            let rest = &segment[idx + "127.0.0.1:".len()..];
            let port_str = rest.split("->").next().unwrap_or(rest).trim();
            if let Ok(p) = port_str.parse::<u16>() {
                return Some(p);
            }
        }
        if let Some(idx) = segment.find("0.0.0.0:") {
            let rest = &segment[idx + "0.0.0.0:".len()..];
            let port_str = rest.split("->").next().unwrap_or(rest).trim();
            if let Ok(p) = port_str.parse::<u16>() {
                return Some(p);
            }
        }
    }
    None
}

fn tcp_reachable(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok()
}
