use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

pub struct PreviewSnapshot {
    pub had_deletions: bool,
    pub at: Instant,
}

pub struct SyncPreviewCache {
    inner: Mutex<HashMap<String, PreviewSnapshot>>,
}

impl SyncPreviewCache {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
        }
    }

    pub async fn store(&self, workspace: &str, had_deletions: bool) {
        self.inner.lock().await.insert(
            workspace.to_string(),
            PreviewSnapshot {
                had_deletions,
                at: Instant::now(),
            },
        );
    }

    pub async fn delete_confirmed_allowed(&self, workspace: &str) -> bool {
        let guard = self.inner.lock().await;
        match guard.get(workspace) {
            Some(s) => {
                s.had_deletions && s.at.elapsed() < Duration::from_secs(600)
            }
            None => false,
        }
    }
}
