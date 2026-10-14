use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

static AGENT_CHILD: Mutex<Option<Child>> = Mutex::new(None);

fn agent_binary() -> PathBuf {
    if let Ok(p) = std::env::var("ANYSPACE_AGENT_BIN") {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sidecar = dir.join("anyspace-agent");
            if sidecar.exists() {
                return sidecar;
            }
            let named = dir.join("anyspace-agent-x86_64-unknown-linux-gnu");
            if named.exists() {
                return named;
            }
        }
    }
    PathBuf::from("anyspace-agent")
}

fn spawn_agent_if_needed() {
    if health_ok() {
        return;
    }
    let bin = agent_binary();
    if !bin.exists() && bin.to_string_lossy() == "anyspace-agent" {
        return;
    }
    let child = Command::new(&bin)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(c) = child {
        *AGENT_CHILD.lock().unwrap() = Some(c);
    }
}

fn health_ok() -> bool {
    std::net::TcpStream::connect("127.0.0.1:9477").is_ok()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    spawn_agent_if_needed();
    tauri::Builder::default()
        .setup(|_| {
            spawn_agent_if_needed();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
