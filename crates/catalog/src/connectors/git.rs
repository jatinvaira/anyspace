use serde_json::{json, Value};

pub fn gh_status() -> Value {
    let out = std::process::Command::new("gh").args(["auth", "status"]).output();
    match out {
        Ok(o) if o.status.success() => {
            json!({ "ok": true, "authenticated": true })
        }
        Ok(o) => {
            json!({
                "ok": false,
                "authenticated": false,
                "code": "gh_not_authenticated",
                "detail": String::from_utf8_lossy(&o.stderr).trim()
            })
        }
        Err(_) => json!({
            "ok": false,
            "code": "gh_missing",
            "message": "Install GitHub CLI (gh) and run gh auth login"
        }),
    }
}

pub fn clone_repo(method: &str, slug: &str, dest: &str, ssh_key_path: Option<&str>) -> Value {
    match method {
        "gh" => {
            let out = std::process::Command::new("gh")
                .args(["repo", "clone", slug, dest])
                .output();
            match out {
                Ok(o) if o.status.success() => json!({ "ok": true, "path": dest }),
                Ok(o) => json!({
                    "ok": false,
                    "stderr": String::from_utf8_lossy(&o.stderr).trim()
                }),
                Err(e) => json!({ "ok": false, "code": "gh_missing", "message": e.to_string() }),
            }
        }
        "ssh" => {
            let mut cmd = std::process::Command::new("git");
            cmd.args(["clone", &format!("git@github.com:{}.git", slug), dest]);
            if let Some(key) = ssh_key_path {
                cmd.env(
                    "GIT_SSH_COMMAND",
                    format!("ssh -i {} -o StrictHostKeyChecking=accept-new", key),
                );
            }
            match cmd.output() {
                Ok(o) if o.status.success() => json!({ "ok": true, "path": dest }),
                Ok(o) => json!({
                    "ok": false,
                    "stderr": String::from_utf8_lossy(&o.stderr).trim()
                }),
                Err(e) => json!({ "ok": false, "message": e.to_string() }),
            }
        }
        _ => json!({ "ok": false, "code": "unsupported_method" }),
    }
}
