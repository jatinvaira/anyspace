use anyspace_config::{known_hosts_path, load_workspace_by_name, WorkspaceFile};
use anyspace_connection_ssh::SshProfile;

pub fn load_ssh_profile(workspace_name: &str) -> Result<SshProfile, String> {
    let ws = load_workspace_by_name(workspace_name).map_err(|e| e.to_string())?;
    let kh = known_hosts_path().to_string_lossy().to_string();
    Ok(SshProfile::from_workspace(workspace_name, &ws.connection, kh))
}

pub fn load_workspace(workspace_name: &str) -> Result<WorkspaceFile, String> {
    load_workspace_by_name(workspace_name).map_err(|e| e.to_string())
}
