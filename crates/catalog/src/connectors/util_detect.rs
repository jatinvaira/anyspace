use serde_json::{json, Value};

const UTILITIES: &[(&str, &str)] = &[
    ("gh", "gh --version"),
    ("rclone", "rclone version"),
    ("docker", "docker --version"),
    ("aws", "aws --version"),
    ("git", "git --version"),
    ("ssh", "ssh -V"),
];

pub fn detect_utilities() -> Value {
    let mut items = vec![];
    for (name, cmd) in UTILITIES {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        let out = std::process::Command::new(parts[0])
            .args(&parts[1..])
            .output();
        let (installed, version) = match out {
            Ok(o) if o.status.success() || !o.stdout.is_empty() || !o.stderr.is_empty() => {
                let text = if !o.stdout.is_empty() {
                    String::from_utf8_lossy(&o.stdout)
                } else {
                    String::from_utf8_lossy(&o.stderr)
                };
                (true, text.lines().next().unwrap_or("").trim().to_string())
            }
            _ => (false, String::new()),
        };
        items.push(json!({
            "name": name,
            "installed": installed,
            "version": version
        }));
    }
    json!({ "utilities": items })
}
