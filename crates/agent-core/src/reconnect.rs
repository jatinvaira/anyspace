use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyspace_config::OperationName;
use serde_json::json;
use tracing::warn;

use crate::connection_track::WantedTunnel;
use crate::dispatcher::AgentDispatcher;
use crate::events::AgentEvent;
use crate::profile::load_ssh_profile;
use crate::ssh_connect::connect_with_host_keys;

fn jitter_ms(base: u64) -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64;
    nanos % (base / 4 + 1)
}

pub fn spawn_reconnect_loop(dispatcher: Arc<AgentDispatcher>) {
    tokio::spawn(async move {
        let mut backoff_ms = 1000u64;
        loop {
            tokio::time::sleep(Duration::from_millis(backoff_ms + jitter_ms(backoff_ms))).await;
            let profiles = dispatcher.track.desired_profiles().await;
            if profiles.is_empty() {
                backoff_ms = 1000;
                continue;
            }
            for profile_id in profiles {
                if dispatcher.is_session_active(&profile_id).await {
                    if !dispatcher.probe_connection(&profile_id).await {
                        dispatcher.drop_profile_session(&profile_id).await;
                        dispatcher
                            .track
                            .set_state(&profile_id, "offline")
                            .await;
                        dispatcher.events.publish(AgentEvent::ConnectionState {
                            profile_id: profile_id.clone(),
                            state: "offline".to_string(),
                        });
                    }
                    continue;
                }
                dispatcher
                    .track
                    .set_state(&profile_id, "offline")
                    .await;
                dispatcher.events.publish(AgentEvent::ConnectionState {
                    profile_id: profile_id.clone(),
                    state: "offline".to_string(),
                });
                dispatcher
                    .track
                    .set_state(&profile_id, "connecting")
                    .await;
                dispatcher.events.publish(AgentEvent::ConnectionState {
                    profile_id: profile_id.clone(),
                    state: "connecting".to_string(),
                });
                let profile = match load_ssh_profile(&profile_id) {
                    Ok(p) => p,
                    Err(e) => {
                        warn!(profile_id, error = %e, "reconnect profile load failed");
                        dispatcher.track.set_state(&profile_id, "failed").await;
                        continue;
                    }
                };
                let result = connect_with_host_keys(&profile, None).await;
                if !result.ok {
                    dispatcher.track.set_state(&profile_id, "failed").await;
                    dispatcher.events.publish(AgentEvent::ConnectionState {
                        profile_id: profile_id.clone(),
                        state: "failed".to_string(),
                    });
                    backoff_ms = (backoff_ms * 2).min(30_000);
                    continue;
                }
                if let Err(e) = dispatcher.establish_session(&profile_id, profile).await {
                    warn!(profile_id, error = %e, "reconnect session failed");
                    dispatcher.track.set_state(&profile_id, "failed").await;
                    backoff_ms = (backoff_ms * 2).min(30_000);
                    continue;
                }
                dispatcher
                    .track
                    .set_state(&profile_id, "connected")
                    .await;
                dispatcher.events.publish(AgentEvent::ConnectionState {
                    profile_id: profile_id.clone(),
                    state: "connected".to_string(),
                });
                backoff_ms = 1000;
                let tunnels = dispatcher.track.wanted_tunnels_for(&profile_id).await;
                for tunnel in tunnels {
                    restore_tunnel(dispatcher.clone(), tunnel).await;
                }
            }
        }
    });
}

async fn restore_tunnel(dispatcher: Arc<AgentDispatcher>, tunnel: WantedTunnel) {
    let _ = dispatcher
        .dispatch(
            OperationName::TunnelOpen,
            json!({
                "workspace": tunnel.workspace,
                "local_port": tunnel.local_port,
                "remote_port": tunnel.remote_port
            }),
        )
        .await;
}
