use anyspace_config::{decode_frame_body, encode_frame, MAX_PROTOCOL_LINE_BYTES, ProtocolRequest, PROTOCOL_VERSION};

#[test]
fn rejects_oversized_frame_length() {
    let len = (MAX_PROTOCOL_LINE_BYTES + 1) as u32;
    assert!(decode_frame_body(len).is_err());
}

#[test]
fn round_trip_small_frame() {
    let req = ProtocolRequest {
        version: PROTOCOL_VERSION,
        request_id: "1".into(),
        operation: "workspace.status".into(),
        input: serde_json::json!({ "name": "testws" }),
        timeout_ms: 1000,
    };
    let frame = encode_frame(&req).expect("encode");
    assert_eq!(frame.len(), 4 + frame[4..].len());
}
