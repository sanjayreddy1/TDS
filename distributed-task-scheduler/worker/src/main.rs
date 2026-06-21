#![allow(dead_code)]

mod config;
mod services;
mod networking;
mod jobs;
mod models;
mod errors;

use config::settings::WorkerSettings;
use log::{error, info, warn};
use networking::scheduler_client::SchedulerClient;
use services::heartbeat_service::HeartbeatService;
use services::job_executor::JobExecutor;
use services::result_sender::ResultSender;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let settings = WorkerSettings::from_env();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(&settings.log_level)).init();

    info!("Starting worker: {}", settings.worker_name);

    let client = Arc::new(RwLock::new(SchedulerClient::new(&settings.scheduler_url)));

    let reg_result = {
        let client = client.read().await;
        client
            .register_worker(&settings.worker_name, &settings.worker_tags)
            .await
    };

    let worker_id = match reg_result {
        Ok(body) => {
            let id_str = body["id"].as_str().unwrap_or("");
            let id = uuid::Uuid::parse_str(id_str)
                .unwrap_or_else(|_| uuid::Uuid::new_v4());
            {
                let mut client = client.write().await;
                client.set_worker_id(id);
            }
            info!("Worker registered with ID: {}", id);
            id
        }
        Err(e) => {
            warn!("Failed to register with scheduler: {}", e);
            let id = uuid::Uuid::new_v4();
            {
                let mut client = client.write().await;
                client.set_worker_id(id);
            }
            info!("Using local worker ID: {}", id);
            id
        }
    };

    let heartbeat_service = HeartbeatService::new(
        client.clone(),
        worker_id,
        settings.worker_name.clone(),
        settings.heartbeat_interval_seconds,
    );
    heartbeat_service.start();

    let executor = JobExecutor::new();
    let result_sender = ResultSender::new(client.clone());

    loop {
        let job = {
            let client = client.read().await;
            client.fetch_job().await
        };

        match job {
            Ok(Some(job)) => {
                info!("Received job {} of type {}", job.id, job.job_type);

                match executor.run_job(&job).await {
                    Ok(result) => {
                        if let Err(e) = result_sender.send_success(job.id, result).await {
                            error!("Failed to send success result: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Job execution failed: {}", e);
                        if let Err(send_err) =
                            result_sender.send_failure(job.id, &e.to_string()).await
                        {
                            error!("Failed to send failure result: {}", send_err);
                        }
                    }
                }
            }
            Ok(None) => {
                sleep(Duration::from_secs(2)).await;
            }
            Err(e) => {
                error!("Failed to fetch job: {}", e);
                sleep(Duration::from_secs(5)).await;
            }
        }
    }
}
