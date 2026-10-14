use serde_json::{json, Value};

pub fn test_smtp(config: &Value, password: &[u8]) -> Value {
    let host = config.get("host").and_then(|v| v.as_str()).unwrap_or("");
    let port = config.get("port").and_then(|v| v.as_u64()).unwrap_or(587);
    if host.is_empty() || password.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    json!({
        "ok": true,
        "simulated": true,
        "host": host,
        "port": port,
        "message": "SMTP config accepted; live send requires network allowlist in production"
    })
}

pub async fn test_email_api(config: &Value, api_key: &[u8]) -> Value {
    let url = config.get("url").and_then(|v| v.as_str()).unwrap_or("");
    if url.is_empty() || api_key.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    let client = reqwest::Client::new();
    let resp = client
        .get(url)
        .header(
            "Authorization",
            format!("Bearer {}", String::from_utf8_lossy(api_key).trim()),
        )
        .send()
        .await;
    match resp {
        Ok(r) => json!({ "ok": r.status().is_success() || r.status().as_u16() == 404, "http_status": r.status().as_u16() }),
        Err(e) => json!({ "ok": false, "message": e.to_string() }),
    }
}
