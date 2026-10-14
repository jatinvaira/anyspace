mod catalog_api;

use anyspace_catalog::{spawn_scheduler, CatalogService};
use anyspace_agent_core::{
    build_diagnostics_bundle, diagnose_workspace, spawn_reconnect_loop, AgentDispatcher,
};
use anyspace_config::{list_workspace_names, workspace_public_config, OperationName, PanelLayout};
use anyspace_extensions::{list_skills, McpAdapter, write_claude_preset, write_cursor_preset};
use async_stream::stream;
use axum::{
    extract::{Path, State},
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
    Json, Router,
};
use futures::stream::Stream;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncBufReadExt;
use tower_http::cors::CorsLayer;
use tracing::info;

#[derive(Clone)]
struct AppState {
    dispatcher: Arc<AgentDispatcher>,
    mcp: Arc<McpAdapter>,
    catalog: Arc<CatalogService>,
}

#[derive(Deserialize)]
struct DispatchBody {
    operation: String,
    input: Value,
}

#[derive(Serialize)]
struct Health {
    ok: bool,
    version: &'static str,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "mcp-stdio") {
        return run_mcp_stdio().await;
    }
    if args.get(1).map(|s| s.as_str()) == Some("diagnose") {
        let name = args.get(2).map(|s| s.as_str()).unwrap_or("invoxbill");
        let report = diagnose_workspace(name).await;
        println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
        return;
    }

    let dispatcher = Arc::new(AgentDispatcher::new());
    spawn_reconnect_loop(dispatcher.clone());
    let mcp = Arc::new(McpAdapter::new(dispatcher.clone()));
    let catalog = Arc::new(CatalogService::new());
    spawn_scheduler(catalog.store.clone());
    let state = AppState {
        dispatcher,
        mcp,
        catalog,
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/dispatch", post(dispatch))
        .route("/events", get(events_sse))
        .route("/workspaces", get(list_workspaces))
        .route("/workspaces/{name}", get(workspace_config))
        .route("/workspaces/{name}/diagnose", get(workspace_diagnose))
        .route("/diagnostics/bundle", post(diagnostics_bundle))
        .route("/layout", get(get_layout).post(save_layout))
        .route("/mcp/tools", get(mcp_tools))
        .route("/mcp/invoke", post(mcp_invoke))
        .route("/extensions/presets", post(write_presets))
        .route("/extensions/skills", get(skills_list))
        .route("/catalog/meta", get(catalog_api::catalog_meta).patch(catalog_api::catalog_meta_patch))
        .route("/resources", get(catalog_api::list_resources).post(catalog_api::create_resource))
        .route("/resources/{id}", axum::routing::patch(catalog_api::patch_resource).delete(catalog_api::delete_resource))
        .route("/resources/{id}/actions/{action}", post(catalog_api::resource_action))
        .route("/projects", get(catalog_api::list_projects).post(catalog_api::create_project))
        .route("/projects/{id}", axum::routing::delete(catalog_api::delete_project))
        .route("/bindings", post(catalog_api::create_binding))
        .route("/secrets", post(catalog_api::write_secret))
        .route("/users", get(catalog_api::list_users).post(catalog_api::create_user))
        .route("/ssh/keys/generate", post(catalog_api::ssh_generate_key))
        .route("/ssh/keys/import", post(catalog_api::ssh_import_key))
        .route("/utilities", get(catalog_api::utilities))
        .route("/catalog/export", get(catalog_api::export_catalog))
        .route("/catalog/import", post(catalog_api::import_catalog))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 9477));
    info!("anyspace-agent listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> Json<Health> {
    Json(Health {
        ok: true,
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn dispatch(
    State(state): State<AppState>,
    Json(body): Json<DispatchBody>,
) -> Json<Value> {
    let op = OperationName::parse(&body.operation);
    let op = match op {
        Some(o) => o,
        None => {
            return Json(json!({ "ok": false, "code": "unknown_operation" }));
        }
    };
    match state.dispatcher.dispatch(op, body.input).await {
        Ok(resp) => Json(json!(resp)),
        Err(e) => Json(json!({ "ok": false, "message": format!("{}", e) })),
    }
}

async fn events_sse(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let mut rx = state.dispatcher.events.subscribe();
    let stream = stream! {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    let payload = serde_json::to_string(&event).unwrap_or_default();
                    yield Ok(Event::default().event("agent").data(payload));
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    };
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn list_workspaces() -> Json<Value> {
    Json(json!({ "workspaces": list_workspace_names() }))
}

async fn workspace_diagnose(Path(name): Path<String>) -> Json<Value> {
    Json(diagnose_workspace(&name).await)
}

async fn workspace_config(Path(name): Path<String>) -> Json<Value> {
    match workspace_public_config(&name) {
        Ok(v) => Json(v),
        Err(e) => Json(json!({ "ok": false, "message": e })),
    }
}

#[derive(Deserialize)]
struct BundleBody {
    workspace: String,
}

async fn diagnostics_bundle(
    State(state): State<AppState>,
    Json(body): Json<BundleBody>,
) -> Json<Value> {
    Json(build_diagnostics_bundle(&body.workspace, &state.dispatcher.track).await)
}

async fn get_layout() -> Json<PanelLayout> {
    let path = layout_path();
    if path.exists() {
        let data = std::fs::read_to_string(&path).unwrap_or_default();
        if let Ok(layout) = serde_yaml::from_str::<PanelLayout>(&data) {
            return Json(layout);
        }
    }
    Json(PanelLayout::default())
}

async fn save_layout(Json(layout): Json<PanelLayout>) -> Json<Health> {
    let path = layout_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let yaml = serde_yaml::to_string(&layout).unwrap_or_default();
    let _ = std::fs::write(&path, yaml);
    Json(Health {
        ok: true,
        version: env!("CARGO_PKG_VERSION"),
    })
}

fn layout_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".anyspace/layout.yaml")
}

async fn mcp_tools(_state: State<AppState>) -> Json<Value> {
    Json(McpAdapter::tool_catalog())
}

async fn mcp_invoke(
    State(state): State<AppState>,
    Json(body): Json<DispatchBody>,
) -> Json<Value> {
    match state.mcp.invoke_tool(&body.operation, body.input).await {
        Ok(resp) => Json(json!(resp)),
        Err(e) => Json(json!({ "ok": false, "message": format!("{}", e) })),
    }
}

#[derive(Deserialize)]
struct PresetBody {
    command: String,
}

async fn write_presets(Json(body): Json<PresetBody>) -> Json<Health> {
    let dir = PathBuf::from(
        std::env::var("HOME")
            .unwrap_or_else(|_| ".".into())
            .to_string(),
    )
    .join(".anyspace/presets");
    let _ = std::fs::create_dir_all(&dir);
    let _ = write_cursor_preset(&dir, &body.command);
    let _ = write_claude_preset(&dir, &body.command);
    Json(Health {
        ok: true,
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn run_mcp_stdio() {
    let dispatcher = Arc::new(AgentDispatcher::new());
    let mcp = McpAdapter::new(dispatcher);
    let stdin = tokio::io::stdin();
    let mut reader = tokio::io::BufReader::new(stdin);
    let mut line = String::new();
    while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
        if let Ok(body) = serde_json::from_str::<DispatchBody>(&line) {
            let resp = mcp.invoke_tool(&body.operation, body.input).await;
            let out = match resp {
                Ok(r) => serde_json::to_string(&r).unwrap_or_default(),
                Err(e) => serde_json::json!({ "ok": false, "message": e.to_string() }).to_string(),
            };
            println!("{}", out);
        }
        line.clear();
    }
}

async fn skills_list() -> Json<Value> {
    let dir = PathBuf::from(
        std::env::var("HOME")
            .unwrap_or_else(|_| ".".into())
            .to_string(),
    )
    .join(".anyspace/skills");
    Json(json!({ "skills": list_skills(&dir) }))
}
