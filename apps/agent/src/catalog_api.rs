use anyspace_catalog::{AppRole, CatalogService, ProjectKind, ResourceKind};
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use crate::AppState;

fn user_header(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("x-anyspace-user")
        .and_then(|v| v.to_str().ok())
}

pub async fn catalog_meta(State(state): State<AppState>) -> Json<Value> {
    match state.catalog.meta() {
        Ok(m) => Json(json!({ "ok": true, "meta": m })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn catalog_meta_patch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.update_meta(&user, body) {
        Ok(m) => Json(json!({ "ok": true, "meta": m })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn list_resources(State(state): State<AppState>) -> Json<Value> {
    match state.catalog.list_resources_redacted() {
        Ok(items) => Json(json!({ "ok": true, "resources": items })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

#[derive(Deserialize)]
pub struct CreateResourceBody {
    kind: String,
    name: String,
    config: Value,
}

pub async fn create_resource(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateResourceBody>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    let kind = parse_kind(&body.kind);
    if kind.is_none() {
        return Json(json!({ "ok": false, "code": "unknown_kind" }));
    }
    match state.catalog.create_resource(&user, kind.unwrap(), body.name, body.config) {
        Ok(r) => Json(json!({ "ok": true, "resource": r })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn patch_resource(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    let name = body.get("name").and_then(|v| v.as_str()).map(String::from);
    let config = body.get("config").cloned();
    match state.catalog.update_resource(&user, &id, name, config) {
        Ok(r) => Json(json!({ "ok": true, "resource": r })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn delete_resource(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.delete_resource(&user, &id) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn resource_action(
    State(state): State<AppState>,
    Path((id, action)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Json<Value> {
    Json(state.catalog.resource_action(&id, &action, body).await)
}

pub async fn list_projects(State(state): State<AppState>) -> Json<Value> {
    match state.catalog.list_projects() {
        Ok(p) => Json(json!({ "ok": true, "projects": p })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

#[derive(Deserialize)]
pub struct CreateProjectBody {
    name: String,
    kind: Option<String>,
}

pub async fn create_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateProjectBody>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    let kind = match body.kind.as_deref() {
        Some("compose_workspace") => ProjectKind::ComposeWorkspace,
        _ => ProjectKind::General,
    };
    match state.catalog.create_project(&user, body.name, kind) {
        Ok(p) => Json(json!({ "ok": true, "project": p })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn delete_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.delete_project(&user, &id) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

#[derive(Deserialize)]
pub struct AssignBody {
    project_id: String,
    resource_id: String,
}

pub async fn create_binding(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<AssignBody>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.assign_resource(&user, &body.project_id, &body.resource_id) {
        Ok(b) => Json(json!({ "ok": true, "binding": b })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

#[derive(Deserialize)]
pub struct SecretBody {
    value: String,
}

pub async fn write_secret(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SecretBody>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.write_secret(&user, &body.value) {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn list_users(State(state): State<AppState>) -> Json<Value> {
    match state.catalog.list_users() {
        Ok(u) => Json(json!({ "ok": true, "users": u })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

#[derive(Deserialize)]
pub struct CreateUserBody {
    display_name: String,
    role: String,
}

pub async fn create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateUserBody>,
) -> Json<Value> {
    let owner = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    let role = match body.role.as_str() {
        "owner" => AppRole::Owner,
        "operator" => AppRole::Operator,
        _ => AppRole::Viewer,
    };
    match state.catalog.create_user(&owner, body.display_name, role) {
        Ok(u) => Json(json!({ "ok": true, "user": u })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn ssh_generate_key(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.ssh_generate_key(&user) {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

#[derive(Deserialize)]
pub struct ImportKeyBody {
    pem: String,
}

pub async fn ssh_import_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ImportKeyBody>,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.ssh_import_key(&user, &body.pem) {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn utilities(State(state): State<AppState>) -> Json<Value> {
    Json(state.catalog.utilities())
}

pub async fn export_catalog(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(axum::http::StatusCode, Vec<u8>), (axum::http::StatusCode, String)> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Err((axum::http::StatusCode::BAD_REQUEST, e.to_string())),
    };
    let bytes = state
        .catalog
        .export_bundle(&user)
        .map_err(|e| (axum::http::StatusCode::FORBIDDEN, e.to_string()))?;
    Ok((axum::http::StatusCode::OK, bytes))
}

pub async fn import_catalog(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Json<Value> {
    let user = match state.catalog.resolve_user(user_header(&headers)) {
        Ok(u) => u,
        Err(e) => return Json(json!({ "ok": false, "message": e.to_string() })),
    };
    match state.catalog.import_bundle(&user, &body) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

fn parse_kind(s: &str) -> Option<ResourceKind> {
    match s {
        "folder" => Some(ResourceKind::Folder),
        "partition" => Some(ResourceKind::Partition),
        "logical_drive" => Some(ResourceKind::LogicalDrive),
        "object_store" => Some(ResourceKind::ObjectStore),
        "host" => Some(ResourceKind::Host),
        "repository" => Some(ResourceKind::Repository),
        "aws_account" => Some(ResourceKind::AwsAccount),
        "cloudflare_worker" => Some(ResourceKind::CloudflareWorker),
        "schedule" => Some(ResourceKind::Schedule),
        "utility" => Some(ResourceKind::Utility),
        "smtp" => Some(ResourceKind::Smtp),
        "email_api" => Some(ResourceKind::EmailApi),
        "openai" => Some(ResourceKind::OpenAi),
        "anthropic" => Some(ResourceKind::Anthropic),
        _ => None,
    }
}
