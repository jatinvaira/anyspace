use anyspace_catalog::{AppRole, CatalogService, CatalogUser, ProjectKind, ResourceKind};

#[test]
fn secret_redaction_and_empty_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let svc = CatalogService::with_test_root(dir.path().to_path_buf());
    let owner = svc.active_user().unwrap();
    let err = svc.write_secret(&owner, "").unwrap_err();
    assert!(err.to_string().contains("empty"));
    let secret = svc.write_secret(&owner, "token").unwrap();
    let reference = secret.get("reference").and_then(|v| v.as_str()).unwrap();
    let res = svc
        .create_resource(
            &owner,
            ResourceKind::OpenAi,
            "llm".into(),
            serde_json::json!({ "api_key_ref": reference }),
        )
        .unwrap();
    let cfg = res.get("config").unwrap().to_string();
    assert!(!cfg.contains("token"));
    assert!(cfg.contains("secret://"));
}

#[test]
fn viewer_cannot_delete_project() {
    let dir = tempfile::tempdir().unwrap();
    let svc = CatalogService::with_test_root(dir.path().to_path_buf());
    let owner = svc.active_user().unwrap();
    let viewer = CatalogUser {
        id: "viewer-1".into(),
        display_name: "V".into(),
        role: AppRole::Viewer,
        project_acl: vec![],
    };
    svc.store.save_user(&viewer).unwrap();
    let project = svc
        .create_project(&owner, "p1".into(), ProjectKind::General)
        .unwrap();
    let err = svc.delete_project(&viewer, &project.id).unwrap_err();
    assert!(err.to_string().contains("owner"));
}

#[test]
fn export_import_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let svc = CatalogService::with_test_root(dir.path().to_path_buf());
    let owner = svc.active_user().unwrap();
    svc.create_resource(
        &owner,
        ResourceKind::Folder,
        "docs".into(),
        serde_json::json!({ "path": "/tmp/docs" }),
    )
    .unwrap();
    let bytes = svc.export_bundle(&owner).unwrap();
    svc.import_bundle(&owner, &bytes).unwrap();
    let list = svc.list_resources_redacted().unwrap();
    assert!(!list.is_empty());
}

#[tokio::test]
async fn gh_missing_is_structured() {
    let dir = tempfile::tempdir().unwrap();
    let svc = CatalogService::with_test_root(dir.path().to_path_buf());
    let owner = svc.active_user().unwrap();
    let res = svc
        .create_resource(
            &owner,
            ResourceKind::Repository,
            "repo".into(),
            serde_json::json!({}),
        )
        .unwrap();
    let id = res.get("id").and_then(|v| v.as_str()).unwrap();
    let out = svc
        .resource_action(id, "gh_status", serde_json::json!({}))
        .await;
    assert!(out.get("code").is_some() || out.get("ok") == Some(&serde_json::Value::Bool(false)));
}

#[test]
fn cron_noop_runs() {
    let dir = tempfile::tempdir().unwrap();
    let svc = CatalogService::with_test_root(dir.path().to_path_buf());
    let owner = svc.active_user().unwrap();
    let res = svc
        .create_resource(
            &owner,
            ResourceKind::Schedule,
            "tick".into(),
            serde_json::json!({ "cron": "0 0 1 1 *", "target": "noop" }),
        )
        .unwrap();
    let id = res.get("id").and_then(|v| v.as_str()).unwrap();
    let out = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(svc.resource_action(id, "run_now", serde_json::json!({})));
    assert_eq!(out.get("ok"), Some(&serde_json::Value::Bool(true)));
}
