use anyspace_config::{encode_frame, OperationName, ProtocolRequest, PROTOCOL_VERSION};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[test]
fn start_then_status_running_with_fake_docker() {
    let fake = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fake-docker.sh");
    let mut path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = std::env::split_paths(&path).collect::<Vec<_>>();
    paths.insert(0, fake.parent().unwrap().to_path_buf());
    path = std::env::join_paths(paths).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_anyspace-runner"))
        .env("PATH", path)
        .env("ANYSPACE_DOCKER_BIN", fake.to_str().unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("runner");
    let start = ProtocolRequest {
        version: PROTOCOL_VERSION,
        request_id: "s".into(),
        operation: OperationName::WorkspaceStart.as_str().into(),
        input: serde_json::json!({ "name": "demo", "idempotency_key": "k1" }),
        timeout_ms: 5000,
    };
    write_frame(child.stdin.as_mut().unwrap(), &start);
    let body = read_frame(child.stdout.as_mut().unwrap());
    assert!(body.contains("\"ok\":true"));
    let status = ProtocolRequest {
        version: PROTOCOL_VERSION,
        request_id: "t".into(),
        operation: OperationName::WorkspaceStatus.as_str().into(),
        input: serde_json::json!({ "name": "demo" }),
        timeout_ms: 5000,
    };
    write_frame(child.stdin.as_mut().unwrap(), &status);
    let body2 = read_frame(child.stdout.as_mut().unwrap());
    assert!(body2.contains("running"));
}

fn write_frame(w: &mut impl Write, req: &ProtocolRequest) {
    let frame = encode_frame(req).unwrap();
    w.write_all(&frame).unwrap();
}

fn read_frame(r: &mut impl Read) -> String {
    let mut len = [0u8; 4];
    r.read_exact(&mut len).unwrap();
    let n = u32::from_be_bytes(len) as usize;
    let mut body = vec![0u8; n];
    r.read_exact(&mut body).unwrap();
    String::from_utf8_lossy(&body).to_string()
}
