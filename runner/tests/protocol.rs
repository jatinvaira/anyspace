use anyspace_config::{encode_frame, ProtocolRequest, PROTOCOL_VERSION};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[test]
fn runner_rejects_unknown_operation() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_anyspace-runner"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("runner binary");
    let req = ProtocolRequest {
        version: PROTOCOL_VERSION,
        request_id: "1".into(),
        operation: "shell.exec".into(),
        input: serde_json::json!({}),
        timeout_ms: 1000,
    };
    let frame = encode_frame(&req).unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(&frame).unwrap();
    }
    let mut stdout = child.stdout.take().unwrap();
    let mut len = [0u8; 4];
    stdout.read_exact(&mut len).unwrap();
    let n = u32::from_be_bytes(len) as usize;
    let mut body = vec![0u8; n];
    stdout.read_exact(&mut body).unwrap();
    assert!(String::from_utf8_lossy(&body).contains("\"ok\":false"));
}
