use std::fs;
use std::path::PathBuf;

use chrono::Utc;
use thiserror::Error;
use uuid::Uuid;

use crate::model::{
    Binding, CatalogMeta, CatalogUser, CATALOG_SCHEMA_VERSION, DeviceRecord, Project,
    ProjectKind, Resource, ScheduleRun,
};
use crate::vault::SecretVault;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("not found")]
    NotFound,
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("io: {0}")]
    Io(String),
}

pub struct CatalogStore {
    root: PathBuf,
    pub vault: SecretVault,
}

impl CatalogStore {
    pub fn from_home() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let anyspace = PathBuf::from(home).join(".anyspace");
        Self {
            root: anyspace.join("catalog"),
            vault: SecretVault::new(anyspace.join("secrets")),
        }
    }

    pub fn with_catalog_root(catalog_root: PathBuf) -> Self {
        let anyspace = catalog_root
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".anyspace"));
        Self {
            root: catalog_root,
            vault: SecretVault::new(anyspace.join("secrets")),
        }
    }

    pub fn ensure_initialized(&self) -> Result<CatalogMeta, StoreError> {
        fs::create_dir_all(&self.root).map_err(|e| StoreError::Io(e.to_string()))?;
        if !self.meta_path().exists() {
            let device = DeviceRecord {
                id: Uuid::new_v4().to_string(),
                name: hostname(),
                os: std::env::consts::OS.to_string(),
                created_at: now(),
            };
            let owner = CatalogUser {
                id: Uuid::new_v4().to_string(),
                display_name: "Owner".into(),
                role: crate::model::AppRole::Owner,
                project_acl: vec![],
            };
            self.save_user(&owner)?;
            let meta = CatalogMeta {
                schema_version: CATALOG_SCHEMA_VERSION,
                owner_user_id: Some(owner.id.clone()),
                active_user_id: Some(owner.id.clone()),
                device: Some(device),
                theme: "dark".into(),
                density: "comfortable".into(),
                hidden_panels: vec![],
            };
            self.save_meta(&meta)?;
            self.sync_workspace_projects()?;
            return Ok(meta);
        }
        let meta = self.load_meta()?;
        self.sync_workspace_projects()?;
        Ok(meta)
    }

    pub fn sync_workspace_projects(&self) -> Result<(), StoreError> {
        let names = anyspace_config::list_workspace_names();
        for name in names {
            let id = format!("ws-{}", name);
            if self.project_path(&id).exists() {
                continue;
            }
            let project = Project {
                id,
                name: name.clone(),
                kind: ProjectKind::ComposeWorkspace,
                workspace_name: Some(name),
                resource_ids: vec![],
                created_at: now(),
                updated_at: now(),
            };
            self.save_project(&project)?;
        }
        Ok(())
    }

    pub fn list_resources(&self) -> Result<Vec<Resource>, StoreError> {
        self.list_ids("resources")
            .into_iter()
            .map(|id| self.load_resource(&id))
            .collect()
    }

    pub fn load_resource(&self, id: &str) -> Result<Resource, StoreError> {
        let path = self.root.join("resources").join(format!("{}.json", id));
        let data = fs::read_to_string(&path).map_err(|_| StoreError::NotFound)?;
        serde_json::from_str(&data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn save_resource(&self, resource: &Resource) -> Result<(), StoreError> {
        let dir = self.root.join("resources");
        fs::create_dir_all(&dir).map_err(|e| StoreError::Io(e.to_string()))?;
        let path = dir.join(format!("{}.json", resource.id));
        let data = serde_json::to_string_pretty(resource).map_err(|e| StoreError::Io(e.to_string()))?;
        fs::write(path, data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn delete_resource(&self, id: &str) -> Result<(), StoreError> {
        let path = self.root.join("resources").join(format!("{}.json", id));
        if path.exists() {
            fs::remove_file(path).map_err(|e| StoreError::Io(e.to_string()))?;
        }
        Ok(())
    }

    pub fn list_projects(&self) -> Result<Vec<Project>, StoreError> {
        self.list_ids("projects")
            .into_iter()
            .map(|id| self.load_project(&id))
            .collect()
    }

    pub fn load_project(&self, id: &str) -> Result<Project, StoreError> {
        let path = self.project_path(id);
        let data = fs::read_to_string(&path).map_err(|_| StoreError::NotFound)?;
        serde_json::from_str(&data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn save_project(&self, project: &Project) -> Result<(), StoreError> {
        fs::create_dir_all(self.root.join("projects")).map_err(|e| StoreError::Io(e.to_string()))?;
        let path = self.project_path(&project.id);
        let data = serde_json::to_string_pretty(project).map_err(|e| StoreError::Io(e.to_string()))?;
        fs::write(path, data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn delete_project(&self, id: &str) -> Result<(), StoreError> {
        let path = self.project_path(id);
        if path.exists() {
            fs::remove_file(path).map_err(|e| StoreError::Io(e.to_string()))?;
        }
        Ok(())
    }

    pub fn list_bindings(&self) -> Result<Vec<Binding>, StoreError> {
        self.list_ids("bindings")
            .into_iter()
            .map(|id| self.load_binding(&id))
            .collect()
    }

    pub fn load_binding(&self, id: &str) -> Result<Binding, StoreError> {
        let path = self.root.join("bindings").join(format!("{}.json", id));
        let data = fs::read_to_string(&path).map_err(|_| StoreError::NotFound)?;
        serde_json::from_str(&data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn save_binding(&self, binding: &Binding) -> Result<(), StoreError> {
        fs::create_dir_all(self.root.join("bindings")).map_err(|e| StoreError::Io(e.to_string()))?;
        let path = self.root.join("bindings").join(format!("{}.json", binding.id));
        let data = serde_json::to_string_pretty(binding).map_err(|e| StoreError::Io(e.to_string()))?;
        fs::write(path, data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn delete_binding(&self, id: &str) -> Result<(), StoreError> {
        let path = self.root.join("bindings").join(format!("{}.json", id));
        if path.exists() {
            fs::remove_file(path).map_err(|e| StoreError::Io(e.to_string()))?;
        }
        Ok(())
    }

    pub fn load_meta(&self) -> Result<CatalogMeta, StoreError> {
        let data = fs::read_to_string(self.meta_path()).map_err(|e| StoreError::Io(e.to_string()))?;
        serde_json::from_str(&data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn save_meta(&self, meta: &CatalogMeta) -> Result<(), StoreError> {
        let data = serde_json::to_string_pretty(meta).map_err(|e| StoreError::Io(e.to_string()))?;
        fs::write(self.meta_path(), data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn list_users(&self) -> Result<Vec<CatalogUser>, StoreError> {
        self.list_ids("users")
            .into_iter()
            .map(|id| self.load_user(&id))
            .collect()
    }

    pub fn load_user(&self, id: &str) -> Result<CatalogUser, StoreError> {
        let path = self.root.join("users").join(format!("{}.json", id));
        let data = fs::read_to_string(&path).map_err(|_| StoreError::NotFound)?;
        serde_json::from_str(&data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn save_user(&self, user: &CatalogUser) -> Result<(), StoreError> {
        fs::create_dir_all(self.root.join("users")).map_err(|e| StoreError::Io(e.to_string()))?;
        let path = self.root.join("users").join(format!("{}.json", user.id));
        let data = serde_json::to_string_pretty(user).map_err(|e| StoreError::Io(e.to_string()))?;
        fs::write(path, data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn append_schedule_run(&self, run: &ScheduleRun) -> Result<(), StoreError> {
        let dir = self.root.join("schedule_runs");
        fs::create_dir_all(&dir).map_err(|e| StoreError::Io(e.to_string()))?;
        let name = format!("{}-{}.json", run.schedule_id, run.started_at.replace(':', ""));
        let data = serde_json::to_string_pretty(run).map_err(|e| StoreError::Io(e.to_string()))?;
        fs::write(dir.join(name), data).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn export_bundle(&self) -> Result<Vec<u8>, StoreError> {
        let payload = serde_json::json!({
            "meta": self.load_meta()?,
            "resources": self.list_resources()?,
            "projects": self.list_projects()?,
            "bindings": self.list_bindings()?,
            "users": self.list_users()?,
        });
        serde_json::to_vec(&payload).map_err(|e| StoreError::Io(e.to_string()))
    }

    pub fn import_bundle(&self, data: &[u8]) -> Result<(), StoreError> {
        let v: serde_json::Value =
            serde_json::from_slice(data).map_err(|e| StoreError::Io(e.to_string()))?;
        if let Some(meta) = v.get("meta") {
            let m: CatalogMeta =
                serde_json::from_value(meta.clone()).map_err(|e| StoreError::Io(e.to_string()))?;
            self.save_meta(&m)?;
        }
        if let Some(arr) = v.get("resources").and_then(|x| x.as_array()) {
            for item in arr {
                let r: Resource =
                    serde_json::from_value(item.clone()).map_err(|e| StoreError::Io(e.to_string()))?;
                self.save_resource(&r)?;
            }
        }
        if let Some(arr) = v.get("projects").and_then(|x| x.as_array()) {
            for item in arr {
                let p: Project =
                    serde_json::from_value(item.clone()).map_err(|e| StoreError::Io(e.to_string()))?;
                self.save_project(&p)?;
            }
        }
        if let Some(arr) = v.get("bindings").and_then(|x| x.as_array()) {
            for item in arr {
                let b: Binding =
                    serde_json::from_value(item.clone()).map_err(|e| StoreError::Io(e.to_string()))?;
                self.save_binding(&b)?;
            }
        }
        if let Some(arr) = v.get("users").and_then(|x| x.as_array()) {
            for item in arr {
                let u: CatalogUser =
                    serde_json::from_value(item.clone()).map_err(|e| StoreError::Io(e.to_string()))?;
                self.save_user(&u)?;
            }
        }
        Ok(())
    }

    fn meta_path(&self) -> PathBuf {
        self.root.join("meta.json")
    }

    fn project_path(&self, id: &str) -> PathBuf {
        self.root.join("projects").join(format!("{}.json", id))
    }

    fn list_ids(&self, sub: &str) -> Vec<String> {
        let dir = self.root.join(sub);
        if !dir.exists() {
            return vec![];
        }
        fs::read_dir(dir)
            .ok()
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter_map(|e| {
                        e.path()
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn now() -> String {
    Utc::now().to_rfc3339()
}

fn hostname() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .unwrap_or_else(|_| "device".into())
}

pub fn new_resource_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_ts() -> String {
    now()
}
