//! Single operation dispatcher for desktop and MCP.

mod connection_track;
mod diagnostics_bundle;
mod dispatcher;
mod events;
mod idempotency;
mod diagnose;
mod profile;
mod reconnect;
mod ssh_connect;
mod sync_preview_cache;
mod sync_push;
mod sync_state;

pub use connection_track::ConnectionTrack;
pub use diagnose::diagnose_workspace;
pub use diagnostics_bundle::build_diagnostics_bundle;

pub use dispatcher::{AgentDispatcher, DispatchError};
pub use reconnect::spawn_reconnect_loop;
pub use events::{AgentEvent, EventBus};
pub use idempotency::IdempotencyStore;
