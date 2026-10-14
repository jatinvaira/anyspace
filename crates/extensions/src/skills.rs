use std::fs;
use std::path::Path;

/// Lists skill folder names containing SKILL.md. O(skills) directory entries.
pub fn list_skills(skills_dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if !skills_dir.is_dir() {
        return out;
    }
    for entry in fs::read_dir(skills_dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() && path.join("SKILL.md").is_file() {
            if let Some(name) = path.file_name() {
                out.push(name.to_string_lossy().to_string());
            }
        }
    }
    out.sort();
    out
}
