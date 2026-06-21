use crate::services::scheduler_service::SchedulerService;
use log::{error, info};
use std::sync::Arc;
use tokio::time::{interval, Duration};

pub fn start_dispatch_loop(service: Arc<SchedulerService>) {
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(1));
        loop {
            ticker.tick().await;
            match service.dispatch_next_job().await {
                Ok(Some(job)) => {
                    info!("Dispatched job {} to worker", job.id);
                }
                Ok(None) => {}
                Err(e) => {
                    error!("Dispatch error: {}", e);
                }
            }
        }
    });
}
