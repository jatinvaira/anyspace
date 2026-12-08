use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

static AGENT_CHILD: Mutex<Option<Child>> = Mutex::new(None);

fn agent_binary() -> PathBuf {
    if let Ok(p) = std::env::var("ANYSPACE_AGENT_BIN") {
        return PathBuf::from(p);
    }
    let candidates: &[&str] = if cfg!(windows) {
        &[
            "anyspace-agent.exe",
            "anyspace-agent-x86_64-pc-windows-msvc.exe",
            "anyspace-agent-aarch64-pc-windows-msvc.exe",
        ]
    } else {
        &[
            "anyspace-agent",
            "anyspace-agent-x86_64-unknown-linux-gnu",
            "anyspace-agent-aarch64-unknown-linux-gnu",
        ]
    };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in candidates {
                let sidecar = dir.join(name);
                if sidecar.exists() {
                    return sidecar;
                }
            }
        }
    }
    PathBuf::from(if cfg!(windows) {
        "anyspace-agent.exe"
    } else {
        "anyspace-agent"
    })
}

fn spawn_agent_if_needed() {
    if health_ok() {
        return;
    }
    let bin = agent_binary();
    if !bin.exists()
        && (bin.to_string_lossy() == "anyspace-agent"
            || bin.to_string_lossy() == "anyspace-agent.exe")
    {
        return;
    }
    let mut cmd = Command::new(&bin);
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    if let Ok(c) = cmd.spawn() {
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
