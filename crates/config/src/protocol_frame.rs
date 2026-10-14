use serde::{de::DeserializeOwned, Serialize};

use crate::protocol::MAX_PROTOCOL_LINE_BYTES;

/// 4-byte big-endian length prefix plus JSON body. O(n) in body size.
pub fn encode_frame<T: Serialize>(value: &T) -> Result<Vec<u8>, serde_json::Error> {
    let body = serde_json::to_vec(value)?;
    if body.len() > MAX_PROTOCOL_LINE_BYTES {
        return Err(serde_json::Error::io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "frame too large",
        )));
    }
    let len = body.len() as u32;
    let mut out = Vec::with_capacity(4 + body.len());
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&body);
    Ok(out)
}

pub fn decode_frame_body(len: u32) -> Result<usize, FrameError> {
    let n = len as usize;
    if n > MAX_PROTOCOL_LINE_BYTES {
        return Err(FrameError::TooLarge);
    }
    Ok(n)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    TooLarge,
    Truncated,
    Json,
}

pub fn parse_frame_json<T: DeserializeOwned>(body: &[u8]) -> Result<T, FrameError> {
    if body.len() > MAX_PROTOCOL_LINE_BYTES {
        return Err(FrameError::TooLarge);
    }
    serde_json::from_slice(body).map_err(|_| FrameError::Json)
}
