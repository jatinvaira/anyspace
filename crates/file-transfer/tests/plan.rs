use anyspace_file_transfer::{ExcludeMatcher, FileEntry, SyncPlanner, TransferAction};
use std::collections::HashMap;

#[test]
fn plan_skips_unchanged_and_flags_remote_newer() {
    let local = vec![FileEntry {
        relative: "a.txt".into(),
        size: 10,
        modified_ms: 100,
    }];
    let remote = HashMap::from([(
        "a.txt".into(),
        FileEntry {
            relative: "a.txt".into(),
            size: 10,
            modified_ms: 200,
        },
    )]);
    let plan = SyncPlanner::new(false).plan(&local, &remote);
    assert_eq!(
        plan.actions[0].1,
        TransferAction::SkipRemoteNewer
    );
}

#[test]
fn exclude_matcher_blocks_env() {
    let ex = ExcludeMatcher::from_patterns(&[".env".to_string()]).unwrap();
    assert!(ex.is_excluded(std::path::Path::new(".env")));
}
