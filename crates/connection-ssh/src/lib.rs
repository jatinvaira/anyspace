//! OpenSSH spawn with a fixed argument list. O(1) per tunnel record.

mod host_keys;
mod profile;
mod session;
mod transfer;
mod tunnel;

pub use host_keys::{
    append_trusted_line, detect_host_key_mismatch, fingerprint_from_keyscan, host_is_trusted,
    scan_host_keys,
};
pub use profile::SshProfile;
pub use session::{ConnectionState, SshSession};
pub use transfer::{scp_from_remote, scp_to_remote, ssh_list_remote_dir};
pub use tunnel::{TunnelHandle, TunnelManager};
