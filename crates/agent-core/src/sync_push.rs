use anyspace_connection_ssh::SshProfile;
use std::process::Stdio;
use std::sync::LazyLock;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::events::{AgentEvent, EventBus};
use crate::sync_state::SyncTransferState;

static SYNC_STATE: LazyLock<SyncTransferState> = LazyLock::new(SyncTransferState::new);

pub async fn cancel_rsync() -> Option<String> {
    SYNC_STATE.cancel().await
}

pub async fn rsync_push(
    profile: &SshProfile,
    local_root: &str,
    remote_dest: &str,
    delete: bool,
    delete_confirmed: bool,
    workspace: &str,
    events: &EventBus,
) -> Result<u64, String> {
    if delete && !delete_confirmed {
        return Err("delete requires delete_confirmed".into());
    }
    let ssh_e = build_rsync_ssh(profile);
    let mut args = vec![
        "rsync".to_string(),
        "-az".to_string(),
        "--partial".to_string(),
        "--info=progress2".to_string(),
        "-e".to_string(),
        ssh_e,
    ];
    if delete && delete_confirmed {
        args.push("--delete".to_string());
    }
    args.push("--checksum".to_string());
    args.push(format!("{}/", local_root.trim_end_matches('/')));
    args.push(remote_dest.to_string());
    let mut child = Command::new(&args[0])
        .args(&args[1..])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stderr = child.stderr.take();
    SYNC_STATE.set_child(child).await;
    if let Some(stderr) = stderr {
        let ws = workspace.to_string();
        let bus = events.clone();
        tokio::spawn(async move {
            let reader = BufReader::new(stderr);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                bus.publish(AgentEvent::SyncProgress {
                    workspace: ws.clone(),
                    path: trimmed.to_string(),
                });
            }
        });
    }
    let status = SYNC_STATE
        .wait_active_child()
        .await
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("rsync failed".into());
    }
    Ok(0)
}

fn build_rsync_ssh(profile: &SshProfile) -> String {
    format!(
        "ssh -p {} -i {} -o StrictHostKeyChecking=yes -o UserKnownHostsFile={}",
        profile.port,
        profile.identity_file,
        profile.known_hosts_file
    )
}
