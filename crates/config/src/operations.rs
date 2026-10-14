use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationName {
    ConnectionTest,
    ConnectionConnect,
    ConnectionDisconnect,
    TunnelOpen,
    TunnelClose,
    TelemetrySample,
    WorkspaceStatus,
    WorkspaceStart,
    WorkspaceStop,
    WorkspaceRestart,
    WorkspaceRemove,
    WorkspaceLogs,
    SyncPreview,
    SyncRemoteManifest,
    SyncPush,
    SyncCancel,
    FileList,
    FileGet,
    FilePut,
}

impl OperationName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ConnectionTest => "connection.test",
            Self::ConnectionConnect => "connection.connect",
            Self::ConnectionDisconnect => "connection.disconnect",
            Self::TunnelOpen => "tunnel.open",
            Self::TunnelClose => "tunnel.close",
            Self::TelemetrySample => "telemetry.sample",
            Self::WorkspaceStatus => "workspace.status",
            Self::WorkspaceStart => "workspace.start",
            Self::WorkspaceStop => "workspace.stop",
            Self::WorkspaceRestart => "workspace.restart",
            Self::WorkspaceRemove => "workspace.remove",
            Self::WorkspaceLogs => "workspace.logs",
            Self::SyncPreview => "sync.preview",
            Self::SyncRemoteManifest => "sync.remote_manifest",
            Self::SyncPush => "sync.push",
            Self::SyncCancel => "sync.cancel",
            Self::FileList => "file.list",
            Self::FileGet => "file.get",
            Self::FilePut => "file.put",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "connection.test" => Some(Self::ConnectionTest),
            "connection.connect" => Some(Self::ConnectionConnect),
            "connection.disconnect" => Some(Self::ConnectionDisconnect),
            "tunnel.open" => Some(Self::TunnelOpen),
            "tunnel.close" => Some(Self::TunnelClose),
            "telemetry.sample" => Some(Self::TelemetrySample),
            "workspace.status" => Some(Self::WorkspaceStatus),
            "workspace.start" => Some(Self::WorkspaceStart),
            "workspace.stop" => Some(Self::WorkspaceStop),
            "workspace.restart" => Some(Self::WorkspaceRestart),
            "workspace.remove" => Some(Self::WorkspaceRemove),
            "workspace.logs" => Some(Self::WorkspaceLogs),
            "sync.preview" => Some(Self::SyncPreview),
            "sync.remote_manifest" => Some(Self::SyncRemoteManifest),
            "sync.push" => Some(Self::SyncPush),
            "sync.cancel" => Some(Self::SyncCancel),
            "file.list" => Some(Self::FileList),
            "file.get" => Some(Self::FileGet),
            "file.put" => Some(Self::FilePut),
            _ => None,
        }
    }

    pub fn all() -> &'static [OperationName] {
        &[
            Self::ConnectionTest,
            Self::ConnectionConnect,
            Self::ConnectionDisconnect,
            Self::TunnelOpen,
            Self::TunnelClose,
            Self::TelemetrySample,
            Self::WorkspaceStatus,
            Self::WorkspaceStart,
            Self::WorkspaceStop,
            Self::WorkspaceRestart,
            Self::WorkspaceRemove,
            Self::WorkspaceLogs,
            Self::SyncPreview,
            Self::SyncRemoteManifest,
            Self::SyncPush,
            Self::SyncCancel,
            Self::FileList,
            Self::FileGet,
            Self::FilePut,
        ]
    }

    pub fn requires_confirm(self) -> bool {
        matches!(self, Self::WorkspaceRemove)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub name: OperationName,
    pub input: OperationInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OperationInput {
    Connection(ConnectionInput),
    WorkspaceAction(WorkspaceActionInput),
    FileList(FileListInput),
    Raw(Value),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionInput {
    pub profile_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceActionInput {
    pub name: String,
    #[serde(default)]
    pub idempotency_key: Option<String>,
    #[serde(default)]
    pub confirm_token: Option<String>,
    #[serde(default)]
    pub service: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileListInput {
    pub name: String,
    #[serde(default)]
    pub relative_path: String,
}
