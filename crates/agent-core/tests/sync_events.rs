use anyspace_agent_core::{AgentEvent, EventBus};

#[tokio::test]
async fn sync_progress_broadcasts_to_subscribers() {
    let bus = EventBus::new(8);
    let mut rx = bus.subscribe();
    bus.publish(AgentEvent::SyncProgress {
        workspace: "ws".into(),
        path: "1/2".into(),
    });
    let evt = rx.recv().await.expect("event");
    match evt {
        AgentEvent::SyncProgress { workspace, path } => {
            assert_eq!(workspace, "ws");
            assert_eq!(path, "1/2");
        }
        other => panic!("unexpected {:?}", other),
    }
}
