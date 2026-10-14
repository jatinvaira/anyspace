use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    HostKeyChanged,
    AuthFailed,
    Timeout,
    Denied,
    OutsideRoot,
    TemplatePolicy,
    Unavailable,
    ConflictRemoteNewer,
    InvalidInput,
    UnknownOperation,
    ProtocolVersion,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("validation: {0}")]
    Validation(String),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}
