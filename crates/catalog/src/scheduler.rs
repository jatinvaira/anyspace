use std::str::FromStr;
use std::sync::Arc;

use chrono::Utc;
use cron::Schedule;
use serde_json::Value;
use tokio::time::{sleep, Duration};
use tracing::warn;

use crate::model::{Resource, ResourceKind, ScheduleRun};
use crate::store::{CatalogStore, now_ts};

pub fn spawn_scheduler(store: Arc<CatalogStore>) {
    tokio::spawn(async move {
        loop {
            if let Err(e) = tick(&store) {
                warn!("scheduler tick: {}", e);
            }
            sleep(Duration::from_secs(30)).await;
        }
    });
}

fn tick(store: &CatalogStore) -> Result<(), String> {
    let resources = store.list_resources().map_err(|e| e.to_string())?;
    for res in resources {
        if res.kind != ResourceKind::Schedule {
            continue;
        }
        if !due_now(&res.config) {
            continue;
        }
        let run = execute_schedule(&res);
        let _ = store.append_schedule_run(&run);
    }
    Ok(())
}

fn due_now(config: &Value) -> bool {
    let expr = config.get("cron").and_then(|v| v.as_str()).unwrap_or("");
    if expr.is_empty() {
        return false;
    }
    let schedule = match Schedule::from_str(expr) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let now = Utc::now();
    schedule
        .upcoming(chrono::Utc)
        .take(1)
        .any(|next| (next - now).num_seconds().abs() < 35)
}

pub fn execute_schedule_public(res: &Resource) -> ScheduleRun {
    execute_schedule(res)
}

fn execute_schedule(res: &Resource) -> ScheduleRun {
    let started = now_ts();
    let target = res.config.get("target").and_then(|v| v.as_str()).unwrap_or("noop");
    let (exit_code, log_tail) = match target {
        "noop" => (Some(0), "noop".into()),
        "local_echo" => {
            let out = std::process::Command::new("echo")
                .arg("anyspace-schedule")
                .output();
            match out {
                Ok(o) => (
                    Some(if o.status.success() { 0 } else { 1 }),
                    String::from_utf8_lossy(&o.stdout).to_string(),
                ),
                Err(e) => (Some(1), e.to_string()),
            }
        }
        other if other.starts_with("http://") || other.starts_with("https://") => {
            let code = std::process::Command::new("curl")
                .args(["-s", "-o", "/dev/null", "-w", "%{http_code}", other])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).parse::<i32>().unwrap_or(1))
                .unwrap_or(1);
            (Some(code), format!("http {}", code))
        }
        _ => (Some(1), "unknown target".into()),
    };
    ScheduleRun {
        schedule_id: res.id.clone(),
        started_at: started,
        finished_at: Some(now_ts()),
        exit_code,
        log_tail,
    }
}
