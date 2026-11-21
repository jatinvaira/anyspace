use anyspace_connection_ssh::SshProfile;
use std::process::Stdio;
use std::sync::LazyLock;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

use crate::events::{AgentEvent, EventBus};
use crate::sync_state::SyncTransferState;

static SYNC_STATE: LazyLock<SyncTransferState> = LazyLock::new(SyncTransferState::new);

pub async fn cancel_rsync() -> Option<String> {
    SYNC_STATE.cancel().await
}

/// Push `local_root` to `remote_dest` (`user@host:~/anyspace/<ws>/`).
/// Uses `rsync` when available, and automatically falls back to `tar` over `ssh`
/// (standard on Windows 10/11 OpenSSH where `rsync` is not preinstalled).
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

    let use_rsync = !cfg!(windows) || command_exists("rsync");
    if use_rsync {
        match run_rsync(
            profile,
            local_root,
            remote_dest,
            delete,
            delete_confirmed,
            workspace,
            events,
        )
        .await
        {
            Ok(n) => return Ok(n),
            Err(e) if e.contains("No such file") || e.contains("not found") || e.contains("program not found") => {
                // Fall through to tar-over-ssh
            }
            Err(e) => return Err(e),
        }
    }

    run_tar_ssh_push(profile, local_root, workspace, events).await
}

fn command_exists(bin: &str) -> bool {
    std::process::Command::new(bin)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

async fn run_rsync(
    profile: &SshProfile,
    local_root: &str,
    remote_dest: &str,
    delete: bool,
    delete_confirmed: bool,
    workspace: &str,
    events: &EventBus,
) -> Result<u64, String> {
    let ssh_e = build_rsync_ssh(profile);
    let clean_local = local_root.trim_end_matches(&['/', '\\'][..]);
    let mut args = vec![
        "rsync".to_string(),
        "-az".to_string(),
        "--partial".to_string(),
        "--info=progress2".to_string(),
        "--exclude=.git".to_string(),
        "--exclude=.env".to_string(),
        "-e".to_string(),
        ssh_e,
    ];
    if delete && delete_confirmed {
        args.push("--delete".to_string());
    }
    args.push("--checksum".to_string());
    args.push(format!("{}/", clean_local));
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

async fn run_tar_ssh_push(
    profile: &SshProfile,
    local_root: &str,
    workspace: &str,
    events: &EventBus,
) -> Result<u64, String> {
    events.publish(AgentEvent::SyncProgress {
        workspace: workspace.to_string(),
        path: "tar-ssh: packing local workspace...".into(),
    });
    let clean_local = local_root.trim_end_matches(&['/', '\\'][..]);
    let mut tar_child = Command::new("tar")
        .args([
            "--exclude=.git",
            "--exclude=.env",
            "--exclude=node_modules",
            "--exclude=target",
            "-czf",
            "-",
            "-C",
            clean_local,
            ".",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("tar spawn failed: {}", e))?;

    let remote_cmd = format!("mkdir -p ~/anyspace/{0} && tar -xzf - -C ~/anyspace/{0}", workspace);
    let ssh_args = profile.build_ssh_args(Some(&remote_cmd));
    let mut ssh_child = Command::new(&ssh_args[0])
        .args(&ssh_args[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ssh spawn failed: {}", e))?;

    let mut tar_out = tar_child.stdout.take().ok_or("tar stdout")?;
    let mut ssh_in = ssh_child.stdin.take().ok_or("ssh stdin")?;
    SYNC_STATE.set_child(ssh_child).await;

    let mut total_bytes: u64 = 0;
    let mut buf = [0u8; 65536];
    loop {
        let n = tar_out
            .read(&mut buf)
            .await
            .map_err(|e| format!("tar read: {}", e))?;
        if n == 0 {
            break;
        }
        ssh_in
            .write_all(&buf[..n])
            .await
            .map_err(|e| format!("ssh write: {}", e))?;
        total_bytes += n as u64;
    }
    drop(ssh_in);
    let _ = tar_child.wait().await;

    events.publish(AgentEvent::SyncProgress {
        workspace: workspace.to_string(),
        path: format!("tar-ssh: transferred {} bytes", total_bytes),
    });

    let status = SYNC_STATE
        .wait_active_child()
        .await
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("tar-over-ssh sync failed".into());
    }
    Ok(total_bytes)
}

fn build_rsync_ssh(profile: &SshProfile) -> String {
    format!(
        "ssh -p {} -i \"{}\" -o StrictHostKeyChecking=yes -o UserKnownHostsFile=\"{}\"",
        profile.port,
        profile.identity_file,
        profile.known_hosts_file
    )
}
