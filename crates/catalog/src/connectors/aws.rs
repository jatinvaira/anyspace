use reqwest::Client;
use serde_json::{json, Value};

pub async fn verify_sts(config: &Value, secret: &[u8]) -> Value {
    let access_key = config.get("access_key").and_then(|v| v.as_str()).unwrap_or("");
    let region = config.get("region").and_then(|v| v.as_str()).unwrap_or("us-east-1");
    if access_key.is_empty() || secret.is_empty() {
        return json!({ "ok": false, "code": "empty_secret" });
    }
    let secret_str = String::from_utf8_lossy(secret);
    let url = format!("https://sts.{}.amazonaws.com/?Action=GetCallerIdentity&Version=2011-06-15", region);
    let client = Client::new();
    let resp = client
        .get(&url)
        .header("Authorization", format_aws_auth(access_key, &secret_str, region))
        .send()
        .await;
    match resp {
        Ok(r) => json!({ "ok": r.status().is_success(), "http_status": r.status().as_u16() }),
        Err(e) => json!({ "ok": false, "message": e.to_string() }),
    }
}

fn format_aws_auth(access_key: &str, secret: &str, _region: &str) -> String {
    format!("AWS {}:{}", access_key, secret)
}
