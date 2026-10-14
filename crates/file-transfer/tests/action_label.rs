use anyspace_file_transfer::{action_label, TransferAction};

#[test]
fn labels_are_stable() {
    assert_eq!(action_label(&TransferAction::Upload), "upload");
    assert_eq!(
        action_label(&TransferAction::SkipRemoteNewer),
        "skip_remote_newer"
    );
}
