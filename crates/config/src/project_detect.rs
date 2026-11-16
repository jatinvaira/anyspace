use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::workspace::{PortForward, RuntimeKind};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedProject {
    pub project_type: String,
    pub label: String,
    pub runtime_kind: RuntimeKind,
    pub template: String,
    pub start_cmd: Option<String>,
    pub build_cmd: Option<String>,
    pub compose_file: Option<String>,
    pub suggested_ports: Vec<PortForward>,
    pub suggested_excludes: Vec<String>,
    pub detected_files: Vec<String>,
}

/// Inspect a local project directory and suggest runtime, excludes, and ports.
pub fn detect_project(path_str: &str) -> Result<DetectedProject, String> {
    let root = Path::new(path_str);
    if !root.exists() {
        return Err(format!("path does not exist: {}", path_str));
    }
    if !root.is_dir() {
        return Err(format!("path is not a directory: {}", path_str));
    }

    let mut detected_files = Vec::new();
    let check_files = [
        "compose.yaml",
        "compose.yml",
        "docker-compose.yaml",
        "docker-compose.yml",
        "compose/compose.yaml",
        "compose/compose.yml",
        "compose/docker-compose.yaml",
        "compose/docker-compose.yml",
        "Dockerfile",
        "package.json",
        "Cargo.toml",
        "pyproject.toml",
        "requirements.txt",
        "go.mod",
        "Makefile",
        "index.html",
    ];
    for f in check_files {
        if root.join(f).exists() {
            detected_files.push(f.to_string());
        }
    }

    let mut base_excludes = vec![".git".to_string(), ".env".to_string()];

    // 1. Docker Compose
    for cf in [
        "compose.yaml",
        "compose.yml",
        "docker-compose.yaml",
        "docker-compose.yml",
        "compose/compose.yaml",
        "compose/compose.yml",
        "compose/docker-compose.yaml",
        "compose/docker-compose.yml",
    ] {
        if root.join(cf).exists() {
            if root.join("package.json").exists() {
                base_excludes.push("node_modules".into());
            }
            if root.join("Cargo.toml").exists() {
                base_excludes.push("target".into());
            }
            return Ok(DetectedProject {
                project_type: "compose".into(),
                label: "Docker Compose".into(),
                runtime_kind: RuntimeKind::Compose,
                template: "docker-compose".into(),
                start_cmd: None,
                build_cmd: None,
                compose_file: Some(cf.into()),
                suggested_ports: vec![PortForward {
                    local: 8080,
                    remote: 8080,
                }],
                suggested_excludes: base_excludes,
                detected_files,
            });
        }
    }

    // 2. Node.js / TypeScript
    if root.join("package.json").exists() {
        base_excludes.extend(["node_modules".into(), "dist".into(), ".next".into()]);
        let pkg = std::fs::read_to_string(root.join("package.json")).unwrap_or_default();
        let start_cmd = if pkg.contains("\"dev\"") {
            "npm install && npm run dev -- --host 0.0.0.0"
        } else if pkg.contains("\"start\"") {
            "npm install && npm start"
        } else {
            "npm install && node index.js"
        };
        let port = if pkg.contains("vite") { 5173 } else { 3000 };
        return Ok(DetectedProject {
            project_type: "node".into(),
            label: "Node.js / TypeScript".into(),
            runtime_kind: RuntimeKind::Process,
            template: "node".into(),
            start_cmd: Some(start_cmd.into()),
            build_cmd: if pkg.contains("\"build\"") {
                Some("npm run build".into())
            } else {
                None
            },
            compose_file: None,
            suggested_ports: vec![PortForward {
                local: port,
                remote: port,
            }],
            suggested_excludes: base_excludes,
            detected_files,
        });
    }

    // 3. Rust
    if root.join("Cargo.toml").exists() {
        base_excludes.push("target".into());
        return Ok(DetectedProject {
            project_type: "rust".into(),
            label: "Rust (Cargo)".into(),
            runtime_kind: RuntimeKind::Process,
            template: "rust".into(),
            start_cmd: Some("cargo run --release".into()),
            build_cmd: Some("cargo build --release".into()),
            compose_file: None,
            suggested_ports: vec![PortForward {
                local: 8080,
                remote: 8080,
            }],
            suggested_excludes: base_excludes,
            detected_files,
        });
    }

    // 4. Python
    if root.join("pyproject.toml").exists() || root.join("requirements.txt").exists() {
        base_excludes.extend([
            ".venv".into(),
            "venv".into(),
            "__pycache__".into(),
            ".pytest_cache".into(),
        ]);
        let start_cmd = if root.join("manage.py").exists() {
            "python3 manage.py runserver 0.0.0.0:8000"
        } else if root.join("main.py").exists() {
            "python3 main.py"
        } else {
            "python3 app.py"
        };
        return Ok(DetectedProject {
            project_type: "python".into(),
            label: "Python".into(),
            runtime_kind: RuntimeKind::Process,
            template: "python".into(),
            start_cmd: Some(start_cmd.into()),
            build_cmd: if root.join("requirements.txt").exists() {
                Some("pip install -r requirements.txt".into())
            } else {
                None
            },
            compose_file: None,
            suggested_ports: vec![PortForward {
                local: 8000,
                remote: 8000,
            }],
            suggested_excludes: base_excludes,
            detected_files,
        });
    }

    // 5. Go
    if root.join("go.mod").exists() {
        base_excludes.push("bin".into());
        return Ok(DetectedProject {
            project_type: "go".into(),
            label: "Go".into(),
            runtime_kind: RuntimeKind::Process,
            template: "go".into(),
            start_cmd: Some("go run .".into()),
            build_cmd: Some("go build ./...".into()),
            compose_file: None,
            suggested_ports: vec![PortForward {
                local: 8080,
                remote: 8080,
            }],
            suggested_excludes: base_excludes,
            detected_files,
        });
    }

    // 6. Makefile
    if root.join("Makefile").exists() {
        return Ok(DetectedProject {
            project_type: "make".into(),
            label: "Makefile Project".into(),
            runtime_kind: RuntimeKind::Process,
            template: "custom".into(),
            start_cmd: Some("make dev".into()),
            build_cmd: Some("make build".into()),
            compose_file: None,
            suggested_ports: vec![PortForward {
                local: 8080,
                remote: 8080,
            }],
            suggested_excludes: base_excludes,
            detected_files,
        });
    }

    // 7. Static / Generic
    Ok(DetectedProject {
        project_type: "static".into(),
        label: "Generic / Static Files".into(),
        runtime_kind: if root.join("index.html").exists() {
            RuntimeKind::Process
        } else {
            RuntimeKind::Static
        },
        template: "generic".into(),
        start_cmd: if root.join("index.html").exists() {
            Some("python3 -m http.server 8080 --bind 0.0.0.0".into())
        } else {
            None
        },
        build_cmd: None,
        compose_file: None,
        suggested_ports: if root.join("index.html").exists() {
            vec![PortForward {
                local: 8080,
                remote: 8080,
            }]
        } else {
            vec![]
        },
        suggested_excludes: base_excludes,
        detected_files,
    })
}
