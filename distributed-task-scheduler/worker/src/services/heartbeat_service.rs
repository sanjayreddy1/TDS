use crate::networking::scheduler_client::SchedulerClient;
use log::{error, info};
use shared::models::heartbeat::Heartbeat;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use uuid::Uuid;

pub struct HeartbeatService {
    client: Arc<RwLock<SchedulerClient>>,
    worker_id: Uuid,
    worker_name: String,
    interval_seconds: u64,
}

impl HeartbeatService {
    pub fn new(
        client: Arc<RwLock<SchedulerClient>>,
        worker_id: Uuid,
        worker_name: String,
        interval_seconds: u64,
    ) -> Self {
        Self {
            client,
            worker_id,
            worker_name,
            interval_seconds,
        }
    }

    pub fn start(&self) {
        let client = self.client.clone();
        let worker_id = self.worker_id;
        let worker_name = self.worker_name.clone();
        let interval_secs = self.interval_seconds;

        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(interval_secs));
            loop {
                ticker.tick().await;
                let heartbeat = Heartbeat::new(
                    worker_id,
                    worker_name.clone(),
                    "online".into(),
                    None,
                );

                let client = client.read().await;
                match client.send_heartbeat(&heartbeat).await {
                    Ok(_) => info!("Heartbeat sent"),
                    Err(e) => error!("Heartbeat failed: {}", e),
                }
            }
        });
    }
}
