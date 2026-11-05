use std::path::PathBuf;

/// Resolve the current user's home directory across Linux, macOS, and Windows.
pub fn user_home_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home);
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return PathBuf::from(profile);
        }
    }
    if let (Ok(drive), Ok(path)) = (std::env::var("HOMEDRIVE"), std::env::var("HOMEPATH")) {
        let combined = format!("{}{}", drive, path);
        if !combined.trim().is_empty() {
            return PathBuf::from(combined);
        }
    }
    PathBuf::from(".")
}

/// Expand a leading `~/` or `~\` against `user_home_dir()`.
pub fn expand_tilde(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        return user_home_dir().join(rest).to_string_lossy().to_string();
    }
    if path == "~" {
        return user_home_dir().to_string_lossy().to_string();
    }
    path.to_string()
}

pub fn anyspace_home() -> PathBuf {
    user_home_dir().join(".anyspace")
}

pub fn known_hosts_path() -> PathBuf {
    anyspace_home().join("known_hosts")
}

pub fn workspace_file_path(name: &str) -> PathBuf {
    anyspace_home().join("workspaces").join(format!("{}.yaml", name))
}
