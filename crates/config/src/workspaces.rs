use std::fs;

use crate::paths::anyspace_home;

/// Lists workspace names from `~/.anyspace/workspaces/*.yaml`.
pub fn list_workspace_names() -> Vec<String> {
    let dir = anyspace_home().join("workspaces");
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    names
}
