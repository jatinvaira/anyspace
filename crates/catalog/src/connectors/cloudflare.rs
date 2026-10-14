use reqwest::Client;
use serde_json::{json, Value};

pub async fn verify_token(token: &[u8]) -> Value {
    if token.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    let token_str = String::from_utf8_lossy(token);
    let client = Client::new();
    let resp = client
        .get("https://api.cloudflare.com/client/v4/user/tokens/verify")
        .header("Authorization", format!("Bearer {}", token_str.trim()))
        .send()
        .await;
    match resp {
        Ok(r) => {
            let ok = r.status().is_success();
            json!({ "ok": ok, "http_status": r.status().as_u16() })
        }
        Err(e) => json!({ "ok": false, "message": e.to_string() }),
    }
}

pub async fn list_workers(account_id: &str, token: &[u8]) -> Value {
    if token.is_empty() || account_id.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    let token_str = String::from_utf8_lossy(token);
    let url = format!(
        "https://api.cloudflare.com/client/v4/accounts/{}/workers/scripts",
        account_id
    );
    let client = Client::new();
    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", token_str.trim()))
        .send()
        .await;
    match resp {
        Ok(r) if r.status().is_success() => {
            let body = r.json::<Value>().await.unwrap_or(json!({}));
            json!({ "ok": true, "data": body })
        }
        Ok(r) => json!({ "ok": false, "http_status": r.status().as_u16() }),
        Err(e) => json!({ "ok": false, "message": e.to_string() }),
    }
}
