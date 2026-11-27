use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::compose::{ensure_under_root, workspace_root};

fn pid_file(name: &str) -> Result<PathBuf, String> {
    Ok(workspace_root(name)?.join(".anyspace.pid"))
}

fn log_file(name: &str) -> Result<PathBuf, String> {
    Ok(workspace_root(name)?.join(".anyspace.log"))
}

fn resolve_workdir(name: &str, workdir_opt: Option<&str>) -> Result<PathBuf, String> {
    let root = workspace_root(name)?;
    if let Some(rel) = workdir_opt.filter(|s| !s.trim().is_empty()) {
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        return ensure_under_root(&root, std::path::Path::new(rel));
    }
    Ok(root)
}

pub fn has_pid_file(name: &str) -> bool {
    pid_file(name).map(|p| p.exists()).unwrap_or(false)
}

pub fn process_status(name: &str) -> String {
    let Ok(pf) = pid_file(name) else {
        return "unknown".into();
    };
    let Ok(raw) = fs::read_to_string(&pf) else {
        return "stopped".into();
    };
    let Ok(pid) = raw.trim().parse::<u32>() else {
        return "stopped".into();
    };
    if is_pid_alive(pid) {
        "running".into()
    } else {
        let _ = fs::remove_file(&pf);
        "stopped".into()
    }
}

fn is_pid_alive(pid: u32) -> bool {
    #[cfg(unix)]
    {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        false
    }
}

pub fn start_process(
    name: &str,
    start_cmd: &str,
    workdir_opt: Option<&str>,
) -> Result<(), String> {
    if start_cmd.trim().is_empty() {
        return Err("startCmd is required for process runtime".into());
    }
    let dir = resolve_workdir(name, workdir_opt)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    if process_status(name) == "running" {
        return Ok(());
    }

    let lf = log_file(name)?;
    let pf = pid_file(name)?;
    let log_out = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lf)
        .map_err(|e| e.to_string())?;
    let log_err = log_out.try_clone().map_err(|e| e.to_string())?;

    let child = Command::new("sh")
        .args(["-c", start_cmd])
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_out))
        .stderr(Stdio::from(log_err))
        .spawn()
        .map_err(|e| format!("failed to spawn process: {}", e))?;

    fs::write(&pf, child.id().to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn stop_process(name: &str, stop_cmd_opt: Option<&str>) -> Result<(), String> {
    if let Some(stop_cmd) = stop_cmd_opt.filter(|s| !s.trim().is_empty()) {
        let dir = workspace_root(name)?;
        let _ = Command::new("sh")
            .args(["-c", stop_cmd])
            .current_dir(&dir)
            .output();
    }
    let pf = pid_file(name)?;
    if let Ok(raw) = fs::read_to_string(&pf) {
        if let Ok(pid) = raw.trim().parse::<u32>() {
            #[cfg(unix)]
            {
                let _ = Command::new("kill")
                    .args(["-TERM", &pid.to_string()])
                    .status();
            }
        }
        let _ = fs::remove_file(&pf);
    }
    Ok(())
}

pub fn process_logs(name: &str, tail: usize) -> String {
    let Ok(lf) = log_file(name) else {
        return String::new();
    };
    let Ok(content) = fs::read_to_string(&lf) else {
        return String::new();
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(tail);
    lines[start..].join("\n")
}
