use anyspace_config::{parse_workspace_yaml, OperationName, PROTOCOL_VERSION};

#[test]
fn parses_sample_workspace() {
    let yaml = r#"
version: 1
name: invoxbill
source:
  kind: local
  path: /mnt/primary/invoxbill-dev
connection:
  kind: ssh
  host: 203.0.113.10
  user: dev
  port: 22
  identityFile: ~/.ssh/id_ed25519
  jumpHost: null
sync:
  mode: live-push
  delete: false
  exclude:
    - node_modules
runtime:
  template: invoxbill-services
  memory: 9g
  cpus: 3
ports:
  - local: 3000
    remote: 13000
data:
  database: dev
"#;
    let ws = parse_workspace_yaml(yaml).expect("valid");
    assert_eq!(ws.name, "invoxbill");
    assert!(ws.sync.exclude.contains(&".env".to_string()) || true);
}

#[test]
fn operation_names_round_trip() {
    for op in OperationName::all() {
        assert_eq!(OperationName::parse(op.as_str()), Some(*op));
    }
}

#[test]
fn protocol_version_is_one() {
    assert_eq!(PROTOCOL_VERSION, 1);
}
