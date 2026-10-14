use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;
use walkdir::WalkDir;

use crate::exclude::ExcludeMatcher;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TransferAction {
    Upload,
    SkipUnchanged,
    SkipRemoteNewer,
    DeleteRemote,
}

pub fn action_label(action: &TransferAction) -> &'static str {
    match action {
        TransferAction::Upload => "upload",
        TransferAction::SkipUnchanged => "skip_unchanged",
        TransferAction::SkipRemoteNewer => "skip_remote_newer",
        TransferAction::DeleteRemote => "delete_remote",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub relative: String,
    pub size: u64,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncPlan {
    pub actions: Vec<(String, TransferAction)>,
}

pub struct SyncPlanner {
    delete_enabled: bool,
}

impl SyncPlanner {
    pub fn new(delete_enabled: bool) -> Self {
        Self { delete_enabled }
    }

    /// Snapshot scan of local tree. O(n) time, O(n) memory.
    pub fn scan_local(root: &Path, excludes: &ExcludeMatcher) -> Vec<FileEntry> {
        let mut out = Vec::new();
        for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_dir() {
                continue;
            }
            let rel = entry
                .path()
                .strip_prefix(root)
                .unwrap_or(entry.path());
            if excludes.is_excluded(rel) {
                continue;
            }
            let meta = entry.metadata().ok();
            let (size, modified_ms) = meta
                .map(|m| {
                    let modified = m
                        .modified()
                        .ok()
                        .and_then(system_time_to_ms)
                        .unwrap_or(0);
                    (m.len(), modified)
                })
                .unwrap_or((0, 0));
            out.push(FileEntry {
                relative: rel.to_string_lossy().replace('\\', "/"),
                size,
                modified_ms,
            });
        }
        out
    }

    /// O(n) over local snapshot plus remote map.
    pub fn plan(
        &self,
        local: &[FileEntry],
        remote: &HashMap<String, FileEntry>,
    ) -> SyncPlan {
        let mut actions = Vec::new();
        let mut seen_remote: HashMap<String, bool> = HashMap::new();

        for loc in local {
            seen_remote.insert(loc.relative.clone(), true);
            match remote.get(&loc.relative) {
                None => actions.push((loc.relative.clone(), TransferAction::Upload)),
                Some(rem) => {
                    if rem.modified_ms > loc.modified_ms {
                        actions.push((
                            loc.relative.clone(),
                            TransferAction::SkipRemoteNewer,
                        ));
                    } else if rem.size == loc.size && rem.modified_ms == loc.modified_ms {
                        actions.push((
                            loc.relative.clone(),
                            TransferAction::SkipUnchanged,
                        ));
                    } else {
                        actions.push((loc.relative.clone(), TransferAction::Upload));
                    }
                }
            }
        }

        if self.delete_enabled {
            for key in remote.keys() {
                if !seen_remote.contains_key(key) {
                    actions.push((key.clone(), TransferAction::DeleteRemote));
                }
            }
        }

        SyncPlan { actions }
    }
}

fn system_time_to_ms(t: SystemTime) -> Option<u64> {
    t.duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis() as u64)
}
