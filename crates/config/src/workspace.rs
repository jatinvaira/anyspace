use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::error::ConfigError;

pub const WORKSPACE_SCHEMA_VERSION: i32 = 1;
const REQUIRED_EXCLUDES: &[&str] = &[".env", ".git"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceFile {
    pub version: i32,
    pub name: String,
    pub source: SourceSpec,
    pub connection: ConnectionSpec,
    pub sync: SyncSpec,
    pub runtime: RuntimeSpec,
    pub ports: Vec<PortForward>,
    #[serde(default)]
    pub data: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceSpec {
    pub kind: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSpec {
    pub kind: String,
    pub host: String,
    pub user: String,
    pub port: u16,
    #[serde(rename = "identityFile")]
    pub identity_file: String,
    #[serde(default, rename = "jumpHost")]
    pub jump_host: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncSpec {
    pub mode: SyncMode,
    #[serde(default)]
    pub delete: bool,
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncMode {
    LivePush,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeKind {
    #[default]
    Auto,
    Compose,
    Process,
    Static,
}

fn default_template() -> String {
    "generic".to_string()
}

fn default_memory() -> String {
    "2g".to_string()
}

fn default_cpus() -> f64 {
    2.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeSpec {
    #[serde(default = "default_template")]
    pub template: String,
    #[serde(default)]
    pub kind: RuntimeKind,
    #[serde(default = "default_memory")]
    pub memory: String,
    #[serde(default = "default_cpus")]
    pub cpus: f64,
    #[serde(default, rename = "startCmd")]
    pub start_cmd: Option<String>,
    #[serde(default, rename = "stopCmd")]
    pub stop_cmd: Option<String>,
    #[serde(default, rename = "buildCmd")]
    pub build_cmd: Option<String>,
    #[serde(default, rename = "composeFile")]
    pub compose_file: Option<String>,
    #[serde(default)]
    pub workdir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortForward {
    pub local: u16,
    pub remote: u16,
}

pub fn load_workspace_by_name(name: &str) -> Result<WorkspaceFile, ConfigError> {
    let path = crate::paths::workspace_file_path(name);
    let yaml = std::fs::read_to_string(&path).map_err(|e| {
        ConfigError::Validation(format!("workspace {} not found: {}", name, e))
    })?;
    parse_workspace_yaml(&yaml)
}

pub fn parse_workspace_yaml(yaml: &str) -> Result<WorkspaceFile, ConfigError> {
    let ws: WorkspaceFile = serde_yaml::from_str(yaml)?;
    validate_workspace(&ws)?;
    Ok(ws)
}

/// O(fields + exclude patterns).
pub fn validate_workspace(ws: &WorkspaceFile) -> Result<(), ConfigError> {
    if ws.version != WORKSPACE_SCHEMA_VERSION {
        return Err(ConfigError::Validation(format!(
            "unsupported workspace version {}; expected {}",
            ws.version,
            WORKSPACE_SCHEMA_VERSION
        )));
    }
    if !is_valid_workspace_name(&ws.name) {
        return Err(ConfigError::Validation(
            "name must be lowercase letter then letters, digits, or hyphen, 1-40 chars".into(),
        ));
    }
    if ws.source.kind != "local" {
        return Err(ConfigError::Validation("source.kind must be local".into()));
    }
    if !is_absolute_path(&ws.source.path) {
        return Err(ConfigError::Validation("source.path must be absolute".into()));
    }
    if ws.connection.kind != "ssh" {
        return Err(ConfigError::Validation("connection.kind must be ssh".into()));
    }
    if ws.sync.mode != SyncMode::LivePush {
        return Err(ConfigError::Validation("sync.mode must be live-push".into()));
    }
    if ws.runtime.cpus <= 0.0 {
        return Err(ConfigError::Validation("runtime.cpus must be > 0".into()));
    }
    for p in &ws.ports {
        if p.local == 0 || p.remote == 0 {
            return Err(ConfigError::Validation("ports must be 1-65535".into()));
        }
    }

    let mut excludes: BTreeSet<String> = ws.sync.exclude.iter().cloned().collect();
    for req in REQUIRED_EXCLUDES {
        excludes.insert(req.to_string());
    }
    if !excludes.contains(".env") || !excludes.contains(".git") {
        return Err(ConfigError::Validation(
            ".env and .git must remain excluded".into(),
        ));
    }
    Ok(())
}

fn is_valid_workspace_name(name: &str) -> bool {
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

fn is_absolute_path(path: &str) -> bool {
    if path.starts_with('/') || path.starts_with("\\\\") {
        return true;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return true;
    }
    std::path::Path::new(path).is_absolute()
}
