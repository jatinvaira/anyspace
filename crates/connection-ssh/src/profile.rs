use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshProfile {
    pub id: String,
    pub host: String,
    pub user: String,
    pub port: u16,
    pub identity_file: String,
    pub jump_host: Option<String>,
    pub known_hosts_file: String,
}

impl SshProfile {
    pub fn from_workspace(
        workspace_name: &str,
        conn: &anyspace_config::ConnectionSpec,
        known_hosts_file: String,
    ) -> Self {
        Self {
            id: workspace_name.to_string(),
            host: conn.host.clone(),
            user: conn.user.clone(),
            port: conn.port,
            identity_file: anyspace_config::expand_tilde(&conn.identity_file),
            jump_host: conn.jump_host.clone(),
            known_hosts_file,
        }
    }

    pub fn build_ssh_args(&self, remote_command: Option<&str>) -> Vec<String> {
        let mut args = vec![
            "ssh".to_string(),
            "-p".to_string(),
            self.port.to_string(),
            "-i".to_string(),
            self.identity_file.clone(),
            "-o".to_string(),
            "StrictHostKeyChecking=yes".to_string(),
            "-o".to_string(),
            format!("UserKnownHostsFile={}", self.known_hosts_file),
            "-o".to_string(),
            "BatchMode=yes".to_string(),
        ];
        if let Some(jump) = &self.jump_host {
            args.push("-J".to_string());
            args.push(jump.clone());
        }
        let target = format!("{}@{}", self.user, self.host);
        if let Some(cmd) = remote_command {
            args.push(target);
            args.push(cmd.to_string());
        } else {
            args.push(target);
        }
        args
    }
}
