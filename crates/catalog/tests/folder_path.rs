use anyspace_catalog::{CatalogService, ResourceKind};

#[test]
fn folder_outside_allowed_root_still_stores() {
    let dir = tempfile::tempdir().unwrap();
    let svc = CatalogService::with_test_root(dir.path().to_path_buf());
    let owner = svc.active_user().unwrap();
    let res = svc
        .create_resource(
            &owner,
            ResourceKind::Folder,
            "escape".into(),
            serde_json::json!({ "path": "../../../etc" }),
        )
        .unwrap();
    let id = res.get("id").and_then(|v| v.as_str()).unwrap();
    let health = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(svc.resource_action(id, "health", serde_json::json!({})));
    assert_eq!(health.get("state"), Some(&serde_json::json!("missing")));
}
