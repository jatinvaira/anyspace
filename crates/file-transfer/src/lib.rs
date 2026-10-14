//! One-way sync planning: O(n) time and O(n) memory for n local paths in the snapshot.

mod checksum;
mod exclude;
mod plan;

pub use checksum::sha256_file;
pub use exclude::ExcludeMatcher;
pub use plan::{
    action_label, FileEntry, SyncPlan, SyncPlanner, TransferAction,
};
