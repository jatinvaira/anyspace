use std::io::{self, Read};

mod compose;
mod health;
mod handler;
mod process;
mod protocol_io;
mod telemetry;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .with_writer(io::stderr)
        .init();
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        match protocol_io::read_request(&mut stdin) {
            Ok(Some(req)) => {
                let resp = handler::handle_request(&req);
                let _ = protocol_io::write_response(&mut stdout, &resp);
            }
            Ok(None) => break,
            Err(e) => {
                eprintln!("protocol read error: {}", e);
                break;
            }
        }
    }
}
