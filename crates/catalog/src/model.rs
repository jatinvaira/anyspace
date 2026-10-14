use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CATALOG_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Folder,
    Partition,
    LogicalDrive,
    ObjectStore,
    Host,
    Repository,
    AwsAccount,
    CloudflareWorker,
    Schedule,
    Utility,
    Smtp,
    EmailApi,
    OpenAi,
    Anthropic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub kind: ResourceKind,
    pub name: String,
    pub config: Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectKind {
    ComposeWorkspace,
    General,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub kind: ProjectKind,
    /// For compose workspaces, legacy YAML name.
    pub workspace_name: Option<String>,
    pub resource_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Binding {
    pub id: String,
    pub project_id: String,
    pub resource_id: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppRole {
    Owner,
    Operator,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogUser {
    pub id: String,
    pub display_name: String,
    pub role: AppRole,
    pub project_acl: Vec<ProjectAcl>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectAcl {
    pub project_id: String,
    pub can_edit: bool,
    pub can_view: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub id: String,
    pub name: String,
    pub os: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogMeta {
    pub schema_version: u32,
    pub owner_user_id: Option<String>,
    pub active_user_id: Option<String>,
    pub device: Option<DeviceRecord>,
    pub theme: String,
    pub density: String,
    pub hidden_panels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleRun {
    pub schedule_id: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub exit_code: Option<i32>,
    pub log_tail: String,
}
