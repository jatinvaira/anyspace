use hmac::{Hmac, Mac};
use reqwest::Client;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::SystemTime;

type HmacSha256 = Hmac<Sha256>;

pub async fn test_bucket(config: &Value, secret: &[u8]) -> Value {
    let endpoint = config.get("endpoint").and_then(|v| v.as_str()).unwrap_or("");
    let bucket = config.get("bucket").and_then(|v| v.as_str()).unwrap_or("");
    let region = config.get("region").and_then(|v| v.as_str()).unwrap_or("auto");
    let access_key = config.get("access_key").and_then(|v| v.as_str()).unwrap_or("");
    if endpoint.is_empty() || bucket.is_empty() || access_key.is_empty() || secret.is_empty() {
        return json!({ "ok": false, "code": "invalid_config" });
    }
    let url = format!(
        "{}/{}/?max-keys=1",
        endpoint.trim_end_matches('/'),
        bucket
    );
    match signed_get(&url, access_key, secret, region, bucket).await {
        Ok(status) => json!({ "ok": status == 200 || status == 404, "http_status": status }),
        Err(e) => json!({ "ok": false, "message": e }),
    }
}

pub async fn list_prefix(config: &Value, secret: &[u8], prefix: &str) -> Value {
    let endpoint = config.get("endpoint").and_then(|v| v.as_str()).unwrap_or("");
    let bucket = config.get("bucket").and_then(|v| v.as_str()).unwrap_or("");
    let region = config.get("region").and_then(|v| v.as_str()).unwrap_or("auto");
    let access_key = config.get("access_key").and_then(|v| v.as_str()).unwrap_or("");
    let url = format!(
        "{}/{}?list-type=2&prefix={}&max-keys=50",
        endpoint.trim_end_matches('/'),
        bucket,
        urlencoding_encode(prefix)
    );
    match signed_get(&url, access_key, secret, region, bucket).await {
        Ok(status) => json!({ "ok": status == 200, "http_status": status }),
        Err(e) => json!({ "ok": false, "message": e }),
    }
}

fn urlencoding_encode(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '/' || c == '-' || c == '_' {
                c.to_string()
            } else {
                format!("%{:02X}", c as u8)
            }
        })
        .collect()
}

async fn signed_get(
    url: &str,
    access_key: &str,
    secret: &[u8],
    region: &str,
    bucket: &str,
) -> Result<u16, String> {
    let client = Client::new();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| e.to_string())?;
    let amz_date = format_amz_date(now.as_secs());
    let date_stamp = amz_date[..8].to_string();
    let host = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("");
    let canonical_uri = format!("/{}", bucket);
    let canonical_query = url.split('?').nth(1).unwrap_or("");
    let canonical_headers = format!("host:{host}\nx-amz-date:{amz_date}\n");
    let signed_headers = "host;x-amz-date";
    let payload_hash = hex::encode(Sha256::digest(b""));
    let canonical_request = format!(
        "GET\n{}\n{}\n{}\n{}\n{}",
        canonical_uri,
        canonical_query,
        canonical_headers,
        signed_headers,
        payload_hash
    );
    let credential_scope = format!("{}/{}/s3/aws4_request", date_stamp, region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{}\n{}",
        amz_date,
        credential_scope,
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );
    let signing_key = signing_key(secret, &date_stamp, region, "s3");
    let signature = hex::encode(sign_hmac(signing_key, string_to_sign.as_bytes()));
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
        access_key,
        credential_scope,
        signed_headers,
        signature
    );
    let resp = client
        .get(url)
        .header("x-amz-date", amz_date)
        .header("Authorization", authorization)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(resp.status().as_u16())
}

fn format_amz_date(secs: u64) -> String {
    use chrono::{TimeZone, Utc};
    let dt = Utc.timestamp_opt(secs as i64, 0).single().unwrap_or_else(Utc::now);
    dt.format("%Y%m%dT%H%M%SZ").to_string()
}

fn signing_key(secret: &[u8], date: &str, region: &str, service: &str) -> Vec<u8> {
    let k_date = sign_hmac(format!("AWS4{}", String::from_utf8_lossy(secret)).as_bytes(), date.as_bytes());
    let k_region = sign_hmac(k_date, region.as_bytes());
    let k_service = sign_hmac(k_region, service.as_bytes());
    sign_hmac(k_service, b"aws4_request")
}

fn sign_hmac(key: impl AsRef<[u8]>, data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key.as_ref()).expect("hmac");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

pub fn rclone_mount_hint() -> Value {
    let which = std::process::Command::new("which")
        .arg("rclone")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    json!({
        "rclone_installed": which,
        "hint": if which { "Use rclone mount from CLI or future agent action" } else { "Install rclone for FUSE mounts" }
    })
}
