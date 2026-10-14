use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_PROTOCOL_LINE_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolRequest {
    pub version: u32,
    pub request_id: String,
    pub operation: String,
    pub input: Value,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolResponse {
    pub request_id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl ProtocolResponse {
    pub fn success(
        request_id: &str,
        operation: &str,
        idempotency_key: Option<String>,
        observed: Option<String>,
        data: Option<Value>,
    ) -> Self {
        Self {
            request_id: request_id.to_string(),
            ok: true,
            operation: Some(operation.to_string()),
            idempotency_key,
            observed,
            code: None,
            message: None,
            data,
        }
    }

    pub fn error(request_id: &str, code: &str, message: &str) -> Self {
        Self {
            request_id: request_id.to_string(),
            ok: false,
            operation: None,
            idempotency_key: None,
            observed: None,
            code: Some(code.to_string()),
            message: Some(message.to_string()),
            data: None,
        }
    }
}

/// Encode one JSON line. Returns None if over the size cap.
pub fn encode_line(value: &impl Serialize) -> Result<Option<String>, serde_json::Error> {
    let line = serde_json::to_string(value)?;
    if line.len() > MAX_PROTOCOL_LINE_BYTES {
        return Ok(None);
    }
    Ok(Some(line))
}
