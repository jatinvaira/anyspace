use anyspace_config::{OperationName, ProtocolRequest, ProtocolResponse, PROTOCOL_VERSION};
use serde_json::Value;
use std::process::Stdio;
use tokio::io::BufReader;
use tokio::process::{ChildStdin, ChildStdout, Command};
use tokio::time::{timeout, Duration};
use uuid::Uuid;

use crate::framed::{read_frame, write_frame};

pub struct RunnerClient {
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl RunnerClient {
    pub async fn spawn_via_ssh(ssh_args: &[String], runner_path: &str) -> Result<Self, String> {
        let mut args = ssh_args.to_vec();
        args.push(runner_path.to_string());
        let mut child = Command::new(&args[0])
            .args(&args[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        Ok(Self {
            stdin,
            stdout: BufReader::new(stdout),
        })
    }

    pub async fn call(
        &mut self,
        operation: OperationName,
        input: Value,
        request_id: &str,
        timeout_ms: u64,
    ) -> Result<ProtocolResponse, String> {
        let req = ProtocolRequest {
            version: PROTOCOL_VERSION,
            request_id: request_id.to_string(),
            operation: operation.as_str().to_string(),
            input,
            timeout_ms,
        };
        write_frame(&mut self.stdin, &req).await?;

        let read = read_frame(&mut self.stdout);
        let resp = timeout(Duration::from_millis(timeout_ms), read)
            .await
            .map_err(|_| "timeout".to_string())??;
        if !resp.ok && resp.code.is_none() {
            return Err("malformed response".to_string());
        }
        Ok(resp)
    }

    pub fn new_request_id() -> String {
        Uuid::new_v4().to_string()
    }
}
