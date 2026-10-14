use std::io::{Read, Write};

use anyspace_config::{
    decode_frame_body, encode_frame, parse_frame_json, ProtocolRequest, ProtocolResponse,
};

pub fn read_request<R: Read>(reader: &mut R) -> Result<Option<ProtocolRequest>, String> {
    let mut len_buf = [0u8; 4];
    match reader.read_exact(&mut len_buf) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e.to_string()),
    }
    let len = u32::from_be_bytes(len_buf);
    let n = decode_frame_body(len).map_err(|_| "denied".to_string())?;
    let mut body = vec![0u8; n];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    let req: ProtocolRequest = parse_frame_json(&body).map_err(|_| "denied".to_string())?;
    Ok(Some(req))
}

pub fn write_response<W: Write>(writer: &mut W, resp: &ProtocolResponse) -> Result<(), String> {
    let frame = encode_frame(resp).map_err(|_| "encode failed".to_string())?;
    writer.write_all(&frame).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())?;
    Ok(())
}
