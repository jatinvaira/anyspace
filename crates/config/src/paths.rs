use std::path::PathBuf;

pub fn anyspace_home() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".anyspace")
}

pub fn known_hosts_path() -> PathBuf {
    anyspace_home().join("known_hosts")
}

pub fn workspace_file_path(name: &str) -> PathBuf {
    anyspace_home().join("workspaces").join(format!("{}.yaml", name))
}
