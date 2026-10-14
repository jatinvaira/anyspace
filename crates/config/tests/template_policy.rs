use anyspace_config::{parse_workspace_yaml, validate_template_start, INVoxBILL_FORBIDDEN_DATABASE};

const SAMPLE: &str = r"
version: 1
name: test
source: { kind: local, path: /tmp/x }
connection:
  kind: ssh
  host: h
  user: u
  port: 22
  identityFile: ~/.ssh/id_ed25519
sync: { mode: live-push, delete: false }
runtime: { template: invoxbill-services, memory: 1g, cpus: 1 }
ports: []
data:
  database: dev
  kafkaGroup: invoxbill-dev
";

#[test]
fn dev_invoxbill_start_allowed() {
    let ws = parse_workspace_yaml(SAMPLE).expect("parse");
    assert!(validate_template_start(&ws).is_ok());
}

#[test]
fn production_database_denied() {
    let mut ws = parse_workspace_yaml(SAMPLE).expect("parse");
    ws.data.insert("database".into(), INVoxBILL_FORBIDDEN_DATABASE.into());
    assert!(validate_template_start(&ws).is_err());
}

#[test]
fn production_kafka_group_denied() {
    let mut ws = parse_workspace_yaml(SAMPLE).expect("parse");
    ws.data.insert(
        "kafkaGroup".into(),
        anyspace_config::INVoxBILL_FORBIDDEN_KAFKA_GROUP.into(),
    );
    assert!(validate_template_start(&ws).is_err());
}
