use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

use crate::profile::SshProfile;

fn remote_workspace_path(profile: &SshProfile, workspace: &str, relative: &str) -> String {
    let rel = relative.trim_start_matches('/');
    format!("{}@{}:~/anyspace/{}/{}", profile.user, profile.host, workspace, rel)
}

pub async fn scp_from_remote(
    profile: &SshProfile,
    workspace: &str,
    relative_path: &str,
    local_dest: &Path,
) -> Result<(), String> {
    if relative_path.contains("..") {
        return Err("outside_root".into());
    }
    let remote = remote_workspace_path(profile, workspace, relative_path);
    let mut args = vec![
        "scp".to_string(),
        "-P".to_string(),
        profile.port.to_string(),
        "-i".to_string(),
        profile.identity_file.clone(),
        "-o".to_string(),
        format!("UserKnownHostsFile={}", profile.known_hosts_file),
        "-o".to_string(),
        "StrictHostKeyChecking=yes".to_string(),
        remote,
        local_dest.to_string_lossy().to_string(),
    ];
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

pub async fn scp_to_remote(
    profile: &SshProfile,
    workspace: &str,
    relative_path: &str,
    local_src: &Path,
) -> Result<(), String> {
    if relative_path.contains("..") {
        return Err("outside_root".into());
    }
    let remote = remote_workspace_path(profile, workspace, relative_path);
    let mut args = vec![
        "scp".to_string(),
        "-P".to_string(),
        profile.port.to_string(),
        "-i".to_string(),
        profile.identity_file.clone(),
        "-o".to_string(),
        format!("UserKnownHostsFile={}", profile.known_hosts_file),
        "-o".to_string(),
        "StrictHostKeyChecking=yes".to_string(),
        local_src.to_string_lossy().to_string(),
        remote,
    ];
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

pub async fn ssh_list_remote_dir(
    profile: &SshProfile,
    workspace: &str,
    relative_path: &str,
) -> Result<String, String> {
    if relative_path.contains("..") {
        return Err("outside_root".into());
    }
    let remote_dir = format!("~/anyspace/{}/{}", workspace, relative_path.trim_start_matches('/'));
    let cmd = format!("ls -la {}", remote_dir);
    let args = profile.build_ssh_args(Some(&cmd));
    let output = Command::new(&args[0])
        .args(&args[1..])
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

