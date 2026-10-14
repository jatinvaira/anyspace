use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::{Child, Command};
use tracing::info;

use crate::profile::SshProfile;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Offline,
    Failed,
}

pub struct SshSession {
    pub profile: SshProfile,
    pub state: ConnectionState,
    pub host_key_fingerprint: Option<String>,
    child: Option<Child>,
}

impl SshSession {
    pub fn new(profile: SshProfile) -> Self {
        Self {
            profile,
            state: ConnectionState::Disconnected,
            host_key_fingerprint: None,
            child: None,
        }
    }

    pub async fn test(&self) -> Result<(), String> {
        let args = self.profile.build_ssh_args(Some("echo ok"));
        let output = Command::new(&args[0])
            .args(&args[1..])
            .output()
            .await
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    pub async fn connect(&mut self) -> Result<String, String> {
        self.state = ConnectionState::Connecting;
        self.test().await?;
        self.state = ConnectionState::Connected;
        let fp = format!("{}:{}", self.profile.host, self.profile.port);
        self.host_key_fingerprint = Some(fp.clone());
        info!(profile = %self.profile.id, "ssh connected");
        Ok(fp)
    }

    pub async fn disconnect(&mut self) -> Result<(), String> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
        }
        self.state = ConnectionState::Disconnected;
        self.host_key_fingerprint = None;
        Ok(())
    }
}
