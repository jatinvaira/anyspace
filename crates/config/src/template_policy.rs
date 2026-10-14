use sha2::{Digest, Sha256};

use crate::workspace::WorkspaceFile;

/// Production markers for denylist checks (hashed at runtime; plaintext not stored in templates).
pub const INVoxBILL_FORBIDDEN_DATABASE: &str =
    "postgresql://invoxbill@prod-db.internal/invoxbill";
pub const INVoxBILL_FORBIDDEN_KAFKA_GROUP: &str = "invoxbill-production";

fn sha256_hex(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    hex::encode(hasher.finalize())
}

/// Refuses start when workspace `data` matches a template denylist entry.
pub fn validate_template_start(ws: &WorkspaceFile) -> Result<(), String> {
    if ws.runtime.template != "invoxbill-services" {
        return Ok(());
    }
    if let Some(db) = ws.data.get("database") {
        if sha256_hex(db) == sha256_hex(INVoxBILL_FORBIDDEN_DATABASE) {
            return Err("start refused: data.database matches production denylist".into());
        }
    }
    if let Some(kafka) = ws.data.get("kafkaGroup") {
        if sha256_hex(kafka) == sha256_hex(INVoxBILL_FORBIDDEN_KAFKA_GROUP) {
            return Err("start refused: data.kafkaGroup matches production denylist".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_database_is_denied() {
        let mut ws = sample_ws();
        ws.data.insert("database".into(), INVoxBILL_FORBIDDEN_DATABASE.into());
        assert!(validate_template_start(&ws).is_err());
    }

    #[test]
    fn dev_database_is_allowed() {
        let ws = sample_ws();
        assert!(validate_template_start(&ws).is_ok());
    }

    fn sample_ws() -> WorkspaceFile {
        serde_yaml::from_str(
            r"
version: 1
name: test
source: { kind: local, path: /tmp/x }
connection:
  kind: ssh
  host: h
  user: u
  port: 22
  identityFile: ~/.ssh/id_ed25519
sync: { mode: live-push, delete: false }
runtime: { template: invoxbill-services, memory: 1g, cpus: 1 }
ports: []
data:
  database: dev
  kafkaGroup: invoxbill-dev
",
        )
        .expect("yaml")
    }
}
