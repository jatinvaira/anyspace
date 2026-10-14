use std::collections::{HashMap, HashSet};
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub struct WantedTunnel {
    pub workspace: String,
    pub local_port: u16,
    pub remote_port: u16,
}

pub struct ConnectionTrack {
    desired_connected: Mutex<HashSet<String>>,
    connection_state: Mutex<HashMap<String, String>>,
    wanted_tunnels: Mutex<Vec<WantedTunnel>>,
}

impl ConnectionTrack {
    pub fn new() -> Self {
        Self {
            desired_connected: Mutex::new(HashSet::new()),
            connection_state: Mutex::new(HashMap::new()),
            wanted_tunnels: Mutex::new(Vec::new()),
        }
    }

    pub async fn set_desired_connected(&self, profile_id: &str, connected: bool) {
        let mut set = self.desired_connected.lock().await;
        if connected {
            set.insert(profile_id.to_string());
        } else {
            set.remove(profile_id);
            let mut tunnels = self.wanted_tunnels.lock().await;
            tunnels.retain(|t| t.workspace != profile_id);
        }
    }

    pub async fn desired_profiles(&self) -> Vec<String> {
        self.desired_connected.lock().await.iter().cloned().collect()
    }

    pub async fn set_state(&self, profile_id: &str, state: &str) {
        self.connection_state
            .lock()
            .await
            .insert(profile_id.to_string(), state.to_string());
    }

    pub async fn state(&self, profile_id: &str) -> Option<String> {
        self.connection_state.lock().await.get(profile_id).cloned()
    }

    pub async fn remember_tunnel(&self, tunnel: WantedTunnel) {
        let mut list = self.wanted_tunnels.lock().await;
        list.retain(|t| {
            !(t.workspace == tunnel.workspace
                && t.local_port == tunnel.local_port
                && t.remote_port == tunnel.remote_port)
        });
        list.push(tunnel);
    }

    pub async fn forget_tunnel(&self, workspace: &str, local_port: u16, remote_port: u16) {
        let mut list = self.wanted_tunnels.lock().await;
        list.retain(|t| {
            !(t.workspace == workspace && t.local_port == local_port && t.remote_port == remote_port)
        });
    }

    pub async fn wanted_tunnels(&self) -> Vec<WantedTunnel> {
        self.wanted_tunnels.lock().await.clone()
    }

    pub async fn wanted_tunnels_for(&self, workspace: &str) -> Vec<WantedTunnel> {
        self.wanted_tunnels
            .lock()
            .await
            .iter()
            .filter(|t| t.workspace == workspace)
            .cloned()
            .collect()
    }
}
