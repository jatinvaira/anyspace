use anyspace_config::{
    decode_frame_body, encode_frame, parse_frame_json, ProtocolRequest, ProtocolResponse,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub async fn write_frame<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    req: &ProtocolRequest,
) -> Result<(), String> {
    let frame = encode_frame(req).map_err(|e| e.to_string())?;
    writer.write_all(&frame).await.map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn read_frame<R: AsyncReadExt + Unpin>(
    reader: &mut R,
) -> Result<ProtocolResponse, String> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .await
        .map_err(|_| "truncated frame".to_string())?;
    let len = u32::from_be_bytes(len_buf);
    let n = decode_frame_body(len).map_err(|_| "frame too large".to_string())?;
    let mut body = vec![0u8; n];
    reader
        .read_exact(&mut body)
        .await
        .map_err(|_| "truncated body".to_string())?;
    parse_frame_json(&body).map_err(|_| "malformed response".to_string())
}
