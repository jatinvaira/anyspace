use tokio::process::Child;
use tokio::sync::Mutex;

pub struct SyncTransferState {
    child: Mutex<Option<Child>>,
    last_completed_path: Mutex<Option<String>>,
}

impl SyncTransferState {
    pub fn new() -> Self {
        Self {
            child: Mutex::new(None),
            last_completed_path: Mutex::new(None),
        }
    }

    pub async fn set_child(&self, child: Child) {
        let mut slot = self.child.lock().await;
        *slot = Some(child);
    }

    pub async fn cancel(&self) -> Option<String> {
        let mut slot = self.child.lock().await;
        if let Some(mut child) = slot.take() {
            let _ = child.kill().await;
        }
        self.last_completed_path.lock().await.clone()
    }

    pub async fn wait_active_child(
        &self,
    ) -> Result<std::process::ExitStatus, std::io::Error> {
        let mut slot = self.child.lock().await;
        if let Some(mut child) = slot.take() {
            return child.wait().await;
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no active sync",
        ))
    }
}
