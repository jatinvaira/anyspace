use anyspace_workspace_client::{DesiredState, ObservedState, WorkspaceReconcile};

#[test]
fn timeout_leaves_unknown_not_success() {
    let mut rec = WorkspaceReconcile::default();
    rec.set_desired("ws", DesiredState::Running);
    assert!(rec.is_pending("ws"));
    rec.mark_unknown("ws");
    assert_eq!(rec.observed("ws"), Some(ObservedState::Unknown));
    assert!(!rec.is_pending("ws"));
}
