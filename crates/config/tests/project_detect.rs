use anyspace_config::{detect_project, parse_workspace_yaml, RuntimeKind};

#[test]
fn windows_absolute_source_path_is_valid() {
    let yaml = r#"
version: 1
name: win-app
source:
  kind: local
  path: C:\Users\dev\projects\win-app
connection:
  kind: ssh
  host: 192.168.1.50
  user: ubuntu
  port: 22
  identityFile: ~/.ssh/id_ed25519
sync:
  mode: live-push
  delete: false
  exclude: [.git, .env, node_modules]
runtime:
  template: node
  kind: process
  startCmd: npm run dev
  memory: 2g
  cpus: 2
ports:
  - local: 5173
    remote: 5173
"#;
    let ws = parse_workspace_yaml(yaml).expect("windows path should validate");
    assert_eq!(ws.runtime.kind, RuntimeKind::Process);
    assert_eq!(ws.runtime.start_cmd.as_deref(), Some("npm run dev"));
}

#[test]
fn detects_node_and_rust_and_compose_projects() {
    let dir = std::env::temp_dir().join(format!("anyspace-detect-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let node_dir = dir.join("node-app");
    std::fs::create_dir_all(&node_dir).unwrap();
    std::fs::write(
        node_dir.join("package.json"),
        r#"{"name":"demo","scripts":{"dev":"vite"}}"#,
    )
    .unwrap();
    let d_node = detect_project(node_dir.to_str().unwrap()).unwrap();
    assert_eq!(d_node.project_type, "node");
    assert_eq!(d_node.runtime_kind, RuntimeKind::Process);
    assert_eq!(d_node.suggested_ports[0].local, 5173);

    let rust_dir = dir.join("rust-app");
    std::fs::create_dir_all(&rust_dir).unwrap();
    std::fs::write(rust_dir.join("Cargo.toml"), "[package]\nname=\"demo\"\n").unwrap();
    let d_rust = detect_project(rust_dir.to_str().unwrap()).unwrap();
    assert_eq!(d_rust.project_type, "rust");
    assert!(d_rust.suggested_excludes.contains(&"target".to_string()));

    let compose_dir = dir.join("compose-app");
    std::fs::create_dir_all(&compose_dir).unwrap();
    std::fs::write(compose_dir.join("compose.yaml"), "services:\n  web:\n    image: nginx\n").unwrap();
    let d_compose = detect_project(compose_dir.to_str().unwrap()).unwrap();
    assert_eq!(d_compose.project_type, "compose");
    assert_eq!(d_compose.runtime_kind, RuntimeKind::Compose);

    let _ = std::fs::remove_dir_all(&dir);
}
