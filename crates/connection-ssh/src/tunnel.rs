use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Stdio;
use tokio::process::Command;
use tracing::info;

use crate::profile::SshProfile;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelHandle {
    pub id: String,
    pub local_port: u16,
    pub remote_port: u16,
    pub bind_address: String,
}

pub struct TunnelManager {
    tunnels: HashMap<String, tokio::process::Child>,
}

impl TunnelManager {
    pub fn new() -> Self {
        Self {
            tunnels: HashMap::new(),
        }
    }

    pub async fn open(
        &mut self,
        profile: &SshProfile,
        tunnel_id: &str,
        local_port: u16,
        remote_port: u16,
    ) -> Result<TunnelHandle, String> {
        let forward = format!(
            "127.0.0.1:{}:127.0.0.1:{}",
            local_port, remote_port
        );
        let mut args = profile.build_ssh_args(None);
        let target_idx = args.len() - 1;
        args.insert(target_idx, "-N".to_string());
        args.insert(target_idx, "-L".to_string());
        args.insert(target_idx, forward);
        let child = Command::new(&args[0])
            .args(&args[1..])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        self.tunnels.insert(tunnel_id.to_string(), child);
        info!(tunnel_id, local_port, remote_port, "tunnel open");
        Ok(TunnelHandle {
            id: tunnel_id.to_string(),
            local_port,
            remote_port,
            bind_address: "127.0.0.1".to_string(),
        })
    }

    pub async fn close(&mut self, tunnel_id: &str) -> Result<(), String> {
        if let Some(mut child) = self.tunnels.remove(tunnel_id) {
            let _ = child.kill().await;
        }
        Ok(())
    }

    pub async fn close_all(&mut self) {
        for (_, mut child) in self.tunnels.drain() {
            let _ = child.kill().await;
        }
    }
}
