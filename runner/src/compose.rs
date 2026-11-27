use std::path::PathBuf;
use std::process::Command;

pub fn docker_bin() -> String {
    std::env::var("ANYSPACE_DOCKER_BIN").unwrap_or_else(|_| "docker".to_string())
}

pub fn workspace_root(name: &str) -> Result<PathBuf, String> {
    if !is_valid_name(name) {
        return Err("invalid workspace name".into());
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    Ok(PathBuf::from(home).join("anyspace").join(name))
}

pub fn compose_project_dir(name: &str) -> Result<PathBuf, String> {
    Ok(workspace_root(name)?.join("compose"))
}

fn is_valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 40 {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_lowercase() {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn is_valid_service(name: &str) -> bool {
    if name.is_empty() || name.len() > 63 {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

pub fn has_compose_file(name: &str, compose_file_opt: Option<&str>) -> bool {
    let Ok(root) = workspace_root(name) else {
        return false;
    };
    if let Some(cf) = compose_file_opt.filter(|s| !s.trim().is_empty()) {
        return root.join(cf).exists();
    }
    let candidates = [
        "compose.yaml",
        "compose.yml",
        "docker-compose.yaml",
        "docker-compose.yml",
        "compose/compose.yaml",
        "compose/compose.yml",
        "compose/docker-compose.yaml",
        "compose/docker-compose.yml",
    ];
    candidates.iter().any(|c| root.join(c).exists())
}

pub fn compose_argv_with_file(
    name: &str,
    compose_file_opt: Option<&str>,
    parts: &[&str],
) -> Result<Vec<String>, String> {
    let root = workspace_root(name)?;
    let mut project_dir = compose_project_dir(name)?;
    let mut explicit_file: Option<PathBuf> = None;

    if let Some(cf) = compose_file_opt.filter(|s| !s.trim().is_empty()) {
        let p = ensure_under_root(&root, std::path::Path::new(cf))?;
        project_dir = p.parent().unwrap_or(&root).to_path_buf();
        explicit_file = Some(p);
    } else {
        for cf in [
            "compose.yaml",
            "compose.yml",
            "docker-compose.yaml",
            "docker-compose.yml",
        ] {
            let p = root.join(cf);
            if p.exists() {
                project_dir = root.clone();
                explicit_file = Some(p);
                break;
            }
        }
    }

    let mut argv = vec![
        docker_bin(),
        "compose".to_string(),
        "--project-directory".to_string(),
        project_dir.to_string_lossy().to_string(),
        "--project-name".to_string(),
        name.to_string(),
    ];
    if let Some(f) = explicit_file {
        argv.push("-f".to_string());
        argv.push(f.to_string_lossy().to_string());
    }
    for p in parts {
        argv.push((*p).to_string());
    }
    Ok(argv)
}

pub fn compose_argv(name: &str, parts: &[&str]) -> Result<Vec<String>, String> {
    compose_argv_with_file(name, None, parts)
}

pub fn run_compose(name: &str, parts: &[&str]) -> Result<std::process::Output, String> {
    run_compose_with_file(name, None, parts)
}

pub fn run_compose_with_file(
    name: &str,
    compose_file_opt: Option<&str>,
    parts: &[&str],
) -> Result<std::process::Output, String> {
    let argv = compose_argv_with_file(name, compose_file_opt, parts)?;
    let bin = &argv[0];
    Command::new(bin)
        .args(&argv[1..])
        .output()
        .map_err(|e| e.to_string())
}

pub fn observed_from_ps(name: &str) -> String {
    observed_from_ps_with_file(name, None)
}

pub fn observed_from_ps_with_file(name: &str, compose_file_opt: Option<&str>) -> String {
    let out = run_compose_with_file(name, compose_file_opt, &["ps", "--format", "json"]);
    match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            if text.trim().is_empty() {
                return "stopped".to_string();
            }
            if text.contains("\"running\"") || text.contains("running") {
                return "running".to_string();
            }
            "stopped".to_string()
        }
        _ => "unknown".to_string(),
    }
}

pub fn ensure_under_root(root: &PathBuf, rel: &std::path::Path) -> Result<PathBuf, String> {
    if rel.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return Err("outside_root".into());
    }
    let joined = root.join(rel);
    let root_canon = root.canonicalize().map_err(|e| e.to_string())?;
    let canon = if joined.exists() {
        joined.canonicalize().map_err(|e| e.to_string())?
    } else {
        joined
    };
    if !canon.starts_with(&root_canon) {
        return Err("outside_root".into());
    }
    Ok(canon)
}
