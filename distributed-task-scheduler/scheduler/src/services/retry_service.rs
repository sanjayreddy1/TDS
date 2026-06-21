use crate::services::scheduler_service::SchedulerService;
use chrono::Utc;
use log::{error, info};
use shared::enums::job_status::JobStatus;
use std::sync::Arc;
use tokio::time::{sleep, Duration};

pub fn start_retry_processor(service: Arc<SchedulerService>) {
    tokio::spawn(async move {
        loop {
            sleep(Duration::from_secs(10)).await;

            let failed = service
                .job_repo
                .find_by_status(&JobStatus::Failed)
                .await;

            match failed {
                Ok(jobs) => {
                    for job in jobs {
                        info!(
                            "Retry processor handling failed job {} (retry {}/{})",
                            job.id, job.retry_count, job.max_retries
                        );
                        handle_job_failure(&service, job.id, job.error_message.unwrap_or_default()).await;
                    }
                }
                Err(e) => {
                    error!("Retry processor failed to query failed jobs: {}", e);
                }
            }
        }
    });
}

pub async fn handle_job_failure(
    service: &SchedulerService,
    job_id: uuid::Uuid,
    error_message: String,
) {
    match service.job_repo.find_by_id(job_id).await {
        Ok(Some(mut job)) => {
            job.retry_count += 1;

            if job.retry_count >= job.max_retries {
                info!(
                    "Job {} failed after {} retries. Moving to dead letter.",
                    job.id, job.max_retries
                );
                if let Err(e) = service
                    .job_repo
                    .update_status(job.id, &JobStatus::DeadLetter, Some(&error_message))
                    .await
                {
                    error!("Failed to move job to dead letter: {}", e);
                }
            } else {
                info!(
                    "Job {} failed. Retry {}/{} after {}s.",
                    job.id, job.retry_count, job.max_retries, job.retry_delay_seconds
                );

                if let Err(e) = service
                    .job_repo
                    .update_status(job.id, &JobStatus::Retrying, Some(&error_message))
                    .await
                {
                    error!("Failed to update job status to retrying: {}", e);
                }

                let srv = service.job_queue.clone();
                let delay = Duration::from_secs(job.retry_delay_seconds);
                tokio::spawn(async move {
                    sleep(delay).await;
                    let mut j = job;
                    j.status = JobStatus::Queued;
                    j.updated_at = Utc::now();
                    srv.enqueue(j).await;
                });
            }
        }
        Ok(None) => {
            error!("Job {} not found for failure handling", job_id);
        }
        Err(e) => {
            error!("Database error handling job failure: {}", e);
        }
    }
}
