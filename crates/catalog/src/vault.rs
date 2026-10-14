use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("secret not found")]
    NotFound,
    #[error("io: {0}")]
    Io(String),
}

pub struct SecretVault {
    root: PathBuf,
}

impl SecretVault {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn from_home() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        Self::new(PathBuf::from(home).join(".anyspace/secrets"))
    }

    pub fn write(&self, plaintext: &[u8]) -> Result<String, VaultError> {
        fs::create_dir_all(&self.root).map_err(|e| VaultError::Io(e.to_string()))?;
        let id = Uuid::new_v4().to_string();
        let path = self.root.join(&id);
        fs::write(&path, plaintext).map_err(|e| VaultError::Io(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(format!("secret://{}", id))
    }

    pub fn read(&self, reference: &str) -> Result<Vec<u8>, VaultError> {
        let id = reference
            .strip_prefix("secret://")
            .ok_or(VaultError::NotFound)?;
        let path = self.root.join(id);
        if !path.exists() {
            return Err(VaultError::NotFound);
        }
        fs::read(&path).map_err(|e| VaultError::Io(e.to_string()))
    }

    pub fn redact_config(value: &serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Object(map) => {
                let mut out = serde_json::Map::new();
                for (k, v) in map {
                    if k.ends_with("_secret_ref")
                        || k.ends_with("_ref")
                        || k == "private_key_ref"
                        || k == "api_key_ref"
                        || k == "password_ref"
                        || k == "token_ref"
                    {
                        if let serde_json::Value::String(s) = v {
                            out.insert(k.clone(), serde_json::Value::String(redact_ref(s)));
                        } else {
                            out.insert(k.clone(), v.clone());
                        }
                    } else if k.contains("secret") && v.is_string() {
                        out.insert(
                            k.clone(),
                            serde_json::Value::String("***".into()),
                        );
                    } else {
                        out.insert(k.clone(), Self::redact_config(v));
                    }
                }
                serde_json::Value::Object(out)
            }
            serde_json::Value::Array(arr) => {
                serde_json::Value::Array(arr.iter().map(Self::redact_config).collect())
            }
            other => other.clone(),
        }
    }
}

fn redact_ref(reference: &str) -> String {
    if reference.starts_with("secret://") {
        let id = reference.trim_start_matches("secret://");
        let mut hasher = Sha256::new();
        hasher.update(id.as_bytes());
        format!("secret://sha256:{}", hex::encode(hasher.finalize())[..12].to_string())
    } else {
        "***".into()
    }
}
