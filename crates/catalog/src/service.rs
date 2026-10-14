use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{json, Value};

use crate::acl::{require_delete, require_mutate};
use crate::connectors::{
    aws, cloudflare, email, git, llm, local, s3, ssh, util_detect,
};
use crate::model::{
    AppRole, Binding, CatalogMeta, CatalogUser, Project, ProjectKind, Resource, ResourceKind,
};
use crate::store::{new_resource_id, now_ts, CatalogStore, StoreError};
use crate::vault::SecretVault;

pub struct CatalogService {
    pub store: Arc<CatalogStore>,
}

impl CatalogService {
    pub fn new() -> Self {
        let store = Arc::new(CatalogStore::from_home());
        let _ = store.ensure_initialized();
        Self { store }
    }

    pub fn with_test_root(base: std::path::PathBuf) -> Self {
        let store = Arc::new(CatalogStore::with_catalog_root(base.join("catalog")));
        let _ = store.ensure_initialized();
        Self { store }
    }

    pub fn active_user(&self) -> Result<CatalogUser, StoreError> {
        let meta = self.store.load_meta()?;
        let uid = meta
            .active_user_id
            .or(meta.owner_user_id)
            .ok_or(StoreError::NotFound)?;
        self.store.load_user(&uid)
    }

    pub fn user_from_header(user_id: Option<&str>) -> Option<String> {
        user_id.map(|s| s.to_string())
    }

    pub fn resolve_user(&self, header_id: Option<&str>) -> Result<CatalogUser, StoreError> {
        if let Some(id) = header_id {
            return self.store.load_user(id);
        }
        self.active_user()
    }

    pub fn list_resources_redacted(&self) -> Result<Vec<Value>, StoreError> {
        let items = self.store.list_resources()?;
        Ok(items
            .into_iter()
            .map(|r| resource_public(&r))
            .collect())
    }

    pub fn create_resource(
        &self,
        user: &CatalogUser,
        kind: ResourceKind,
        name: String,
        config: Value,
    ) -> Result<Value, StoreError> {
        require_mutate(user)?;
        let now = now_ts();
        let resource = Resource {
            id: new_resource_id(),
            kind,
            name,
            config,
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.save_resource(&resource)?;
        Ok(resource_public(&resource))
    }

    pub fn update_resource(
        &self,
        user: &CatalogUser,
        id: &str,
        name: Option<String>,
        config: Option<Value>,
    ) -> Result<Value, StoreError> {
        require_mutate(user)?;
        let mut resource = self.store.load_resource(id)?;
        if let Some(n) = name {
            resource.name = n;
        }
        if let Some(c) = config {
            resource.config = c;
        }
        resource.updated_at = now_ts();
        self.store.save_resource(&resource)?;
        Ok(resource_public(&resource))
    }

    pub fn delete_resource(&self, user: &CatalogUser, id: &str) -> Result<(), StoreError> {
        require_mutate(user)?;
        self.store.delete_resource(id)
    }

    pub fn list_projects(&self) -> Result<Vec<Project>, StoreError> {
        self.store.list_projects()
    }

    pub fn create_project(
        &self,
        user: &CatalogUser,
        name: String,
        kind: ProjectKind,
    ) -> Result<Project, StoreError> {
        require_mutate(user)?;
        let now = now_ts();
        let project = Project {
            id: new_resource_id(),
            name,
            kind,
            workspace_name: None,
            resource_ids: vec![],
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.save_project(&project)?;
        Ok(project)
    }

    pub fn delete_project(&self, user: &CatalogUser, id: &str) -> Result<(), StoreError> {
        require_delete(user)?;
        self.store.delete_project(id)
    }

    pub fn assign_resource(
        &self,
        user: &CatalogUser,
        project_id: &str,
        resource_id: &str,
    ) -> Result<Binding, StoreError> {
        require_mutate(user)?;
        let mut project = self.store.load_project(project_id)?;
        if !project.resource_ids.contains(&resource_id.to_string()) {
            project.resource_ids.push(resource_id.to_string());
            project.updated_at = now_ts();
            self.store.save_project(&project)?;
        }
        let binding = Binding {
            id: new_resource_id(),
            project_id: project_id.to_string(),
            resource_id: resource_id.to_string(),
            role: "attached".into(),
            created_at: now_ts(),
        };
        self.store.save_binding(&binding)?;
        Ok(binding)
    }

    pub fn write_secret(&self, user: &CatalogUser, plaintext: &str) -> Result<Value, StoreError> {
        require_mutate(user)?;
        if plaintext.is_empty() {
            return Err(StoreError::Conflict("empty secret".into()));
        }
        let reference = self
            .store
            .vault
            .write(plaintext.as_bytes())
            .map_err(|e| StoreError::Io(e.to_string()))?;
        Ok(json!({ "ok": true, "reference": reference }))
    }

    pub fn meta(&self) -> Result<CatalogMeta, StoreError> {
        self.store.load_meta()
    }

    pub fn update_meta(&self, user: &CatalogUser, patch: Value) -> Result<CatalogMeta, StoreError> {
        require_mutate(user)?;
        let mut meta = self.store.load_meta()?;
        if let Some(t) = patch.get("theme").and_then(|v| v.as_str()) {
            meta.theme = t.to_string();
        }
        if let Some(d) = patch.get("density").and_then(|v| v.as_str()) {
            meta.density = d.to_string();
        }
        if let Some(panels) = patch.get("hidden_panels").and_then(|v| v.as_array()) {
            meta.hidden_panels = panels
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();
        }
        self.store.save_meta(&meta)?;
        Ok(meta)
    }

    pub fn list_users(&self) -> Result<Vec<CatalogUser>, StoreError> {
        self.store.list_users()
    }

    pub fn create_user(
        &self,
        owner: &CatalogUser,
        display_name: String,
        role: AppRole,
    ) -> Result<CatalogUser, StoreError> {
        if owner.role != AppRole::Owner {
            return Err(StoreError::Conflict("only owner creates users".into()));
        }
        let user = CatalogUser {
            id: new_resource_id(),
            display_name,
            role,
            project_acl: vec![],
        };
        self.store.save_user(&user)?;
        Ok(user)
    }

    pub async fn resource_action(&self, id: &str, action: &str, body: Value) -> Value {
        let resource = match self.store.load_resource(id) {
            Ok(r) => r,
            Err(_) => return json!({ "ok": false, "code": "not_found" }),
        };
        match resource.kind {
            ResourceKind::Folder => match action {
                "health" => {
                    let path = resource.config.get("path").and_then(|v| v.as_str()).unwrap_or("");
                    local::folder_health(path)
                }
                _ => json!({ "ok": false, "code": "unknown_action" }),
            },
            ResourceKind::Partition | ResourceKind::LogicalDrive => match action {
                "list_devices" => local::list_block_devices(),
                "mount" => {
                    let dev = body.get("device").and_then(|v| v.as_str()).unwrap_or("");
                    let mp = body.get("mount_point").and_then(|v| v.as_str()).unwrap_or("/mnt/anyspace");
                    match local::mount_partition(dev, mp) {
                        Ok(v) => v,
                        Err(e) => json!({ "ok": false, "message": e }),
                    }
                }
                "unmount" => {
                    let dev = body.get("device").and_then(|v| v.as_str()).unwrap_or("");
                    match local::unmount_device(dev) {
                        Ok(v) => v,
                        Err(e) => json!({ "ok": false, "message": e }),
                    }
                }
                _ => json!({ "ok": false, "code": "unknown_action" }),
            },
            ResourceKind::ObjectStore => {
                let secret_ref = resource
                    .config
                    .get("secret_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "test" => s3::test_bucket(&resource.config, &secret).await,
                    "browse" => {
                        let prefix = body.get("prefix").and_then(|v| v.as_str()).unwrap_or("");
                        s3::list_prefix(&resource.config, &secret, prefix).await
                    }
                    "rclone_hint" => s3::rclone_mount_hint(),
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::Host => match action {
                "health" => ssh::host_health(&resource.config),
                _ => json!({ "ok": false, "code": "unknown_action" }),
            },
            ResourceKind::Repository => match action {
                "gh_status" => git::gh_status(),
                "clone" => {
                    let method = body.get("method").and_then(|v| v.as_str()).unwrap_or("gh");
                    let slug = body.get("slug").and_then(|v| v.as_str()).unwrap_or("");
                    let dest = body.get("dest").and_then(|v| v.as_str()).unwrap_or("/tmp/clone");
                    let key = resource.config.get("ssh_key_path").and_then(|v| v.as_str());
                    git::clone_repo(method, slug, dest, key)
                }
                _ => json!({ "ok": false, "code": "unknown_action" }),
            },
            ResourceKind::AwsAccount => {
                let secret_ref = resource
                    .config
                    .get("secret_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "verify" => aws::verify_sts(&resource.config, &secret).await,
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::CloudflareWorker => {
                let secret_ref = resource
                    .config
                    .get("token_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "verify" => cloudflare::verify_token(&secret).await,
                    "list_workers" => {
                        let account = resource
                            .config
                            .get("account_id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        cloudflare::list_workers(account, &secret).await
                    }
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::Smtp => {
                let secret_ref = resource
                    .config
                    .get("password_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "test" => email::test_smtp(&resource.config, &secret),
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::EmailApi => {
                let secret_ref = resource
                    .config
                    .get("api_key_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "test" => email::test_email_api(&resource.config, &secret).await,
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::OpenAi => {
                let secret_ref = resource
                    .config
                    .get("api_key_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "test" => llm::test_openai(&secret).await,
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::Anthropic => {
                let secret_ref = resource
                    .config
                    .get("api_key_ref")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let secret = self.read_secret_bytes(secret_ref);
                match action {
                    "test" => llm::test_anthropic(&secret).await,
                    _ => json!({ "ok": false, "code": "unknown_action" }),
                }
            }
            ResourceKind::Schedule => match action {
                "run_now" => {
                    let run = crate::scheduler::execute_schedule_public(&resource);
                    let _ = self.store.append_schedule_run(&run);
                    json!({ "ok": true, "run": run })
                }
                _ => json!({ "ok": false, "code": "unknown_action" }),
            },
            ResourceKind::Utility => util_detect::detect_utilities(),
        }
    }

    pub fn ssh_generate_key(&self, user: &CatalogUser) -> Result<Value, StoreError> {
        require_mutate(user)?;
        let keys = keys_dir();
        ssh::generate_ed25519_key(&keys).map_err(|e| StoreError::Io(e))
    }

    pub fn ssh_import_key(&self, user: &CatalogUser, pem: &str) -> Result<Value, StoreError> {
        require_mutate(user)?;
        let keys = keys_dir();
        ssh::import_key(&keys, pem).map_err(|e| StoreError::Io(e))
    }

    pub fn utilities(&self) -> Value {
        util_detect::detect_utilities()
    }

    pub fn export_bundle(&self, user: &CatalogUser) -> Result<Vec<u8>, StoreError> {
        if user.role != AppRole::Owner {
            return Err(StoreError::Conflict("only owner exports".into()));
        }
        self.store.export_bundle()
    }

    pub fn import_bundle(&self, user: &CatalogUser, data: &[u8]) -> Result<(), StoreError> {
        if user.role != AppRole::Owner {
            return Err(StoreError::Conflict("only owner imports".into()));
        }
        self.store.import_bundle(data)
    }

    fn read_secret_bytes(&self, reference: &str) -> Vec<u8> {
        if reference.is_empty() {
            return vec![];
        }
        self.store
            .vault
            .read(reference)
            .unwrap_or_default()
    }
}

fn resource_public(r: &Resource) -> Value {
    json!({
        "id": r.id,
        "kind": r.kind,
        "name": r.name,
        "config": SecretVault::redact_config(&r.config),
        "created_at": r.created_at,
        "updated_at": r.updated_at,
    })
}

fn keys_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".anyspace/keys")
}
