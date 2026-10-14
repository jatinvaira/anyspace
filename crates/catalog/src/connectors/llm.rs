use reqwest::Client;
use serde_json::{json, Value};

pub async fn test_openai(api_key: &[u8]) -> Value {
    if api_key.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    let key = String::from_utf8_lossy(api_key).trim().to_string();
    let client = Client::new();
    let resp = client
        .get("https://api.openai.com/v1/models")
        .header("Authorization", format!("Bearer {}", key))
        .send()
        .await;
    match resp {
        Ok(r) => json!({ "ok": r.status().is_success(), "http_status": r.status().as_u16() }),
        Err(e) => json!({ "ok": false, "message": e.to_string() }),
    }
}

pub async fn test_anthropic(api_key: &[u8]) -> Value {
    if api_key.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    let key = String::from_utf8_lossy(api_key).trim().to_string();
    let client = Client::new();
    let resp = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .body(r#"{"model":"claude-3-5-haiku-20241022","max_tokens":1,"messages":[{"role":"user","content":"hi"}]}"#)
        .send()
        .await;
    match resp {
        Ok(r) => {
            let status = r.status().as_u16();
            json!({ "ok": status == 200 || status == 400, "http_status": status })
        }
        Err(e) => json!({ "ok": false, "message": e.to_string() }),
    }
}
