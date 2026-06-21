use crate::config::settings::Settings;
use crate::worker_manager::worker_registry::WorkerRegistry;
use log::info;
use std::sync::Arc;
use tokio::time::{interval, Duration};

pub fn start_heartbeat_monitor(
    registry: Arc<WorkerRegistry>,
    settings: Arc<Settings>,
) {
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(settings.heartbeat_interval_seconds));
        loop {
            ticker.tick().await;
            let dead = registry
                .remove_dead_workers(settings.worker_timeout_seconds)
                .await;
            if !dead.is_empty() {
                info!("Removed {} dead worker(s): {:?}", dead.len(), dead);
            }
            let count = registry.worker_count().await;
            info!("Active workers: {}", count);
        }
    });
}
