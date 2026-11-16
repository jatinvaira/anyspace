//! Shared workspace schema, operation types, and runner protocol.
//!
//! Complexity: validation is O(fields); exclude compilation is O(patterns).

mod error;
mod layout;
mod operations;
mod paths;
mod project_detect;
mod protocol;
mod protocol_frame;
mod template_policy;
mod workspace;
mod workspace_public;
mod workspaces;

pub use error::{ConfigError, ErrorCode};
pub use layout::{PanelLayout, PanelState};
pub use operations::{
    ConnectionInput, FileListInput, Operation, OperationInput, OperationName, WorkspaceActionInput,
};
pub use paths::{anyspace_home, expand_tilde, known_hosts_path, user_home_dir, workspace_file_path};
pub use project_detect::{detect_project, DetectedProject};
pub use protocol::{
    encode_line, MAX_PROTOCOL_LINE_BYTES, PROTOCOL_VERSION, ProtocolRequest, ProtocolResponse,
};
pub use protocol_frame::{
    decode_frame_body, encode_frame, parse_frame_json, FrameError,
};
pub use template_policy::{
    validate_template_start, INVoxBILL_FORBIDDEN_DATABASE, INVoxBILL_FORBIDDEN_KAFKA_GROUP,
};
pub use workspace::{
    load_workspace_by_name, parse_workspace_yaml, ConnectionSpec, PortForward, RuntimeKind,
    RuntimeSpec, SourceSpec, SyncMode, SyncSpec, WorkspaceFile, validate_workspace,
};
pub use workspace_public::workspace_public_config;
pub use workspaces::list_workspace_names;
