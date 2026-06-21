use crate::errors::app_error::AppError;
use crate::queue::job_queue::JobQueue;
use crate::queue::priority_queue::PriorityJobQueue;
use crate::repository::job_repository::JobRepository;
use crate::repository::worker_repository::WorkerRepository;
use crate::services::retry_service::handle_job_failure;
use crate::worker_manager::worker_registry::WorkerRegistry;
use chrono::Utc;
use redis::aio::ConnectionManager;
use serde::Serialize;
use shared::dto::create_job::CreateJobRequest;
use shared::dto::job_response::{JobResponse, ListJobsResponse};
use shared::dto::worker_status::{ListWorkersResponse, RegisterWorkerRequest, WorkerStatusResponse};
use shared::enums::job_status::JobStatus;
use shared::enums::priority::Priority;
use shared::models::heartbeat::Heartbeat;
use shared::models::job::Job;
use shared::models::worker::Worker;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct MetricsResponse {
    pub workers_online: usize,
    pub workers_total: usize,
    pub jobs_pending: i64,
    pub jobs_running: i64,
    pub jobs_completed: i64,
    pub jobs_failed: i64,
    pub queue_size: usize,
    pub version: String,
}

pub struct SchedulerService {
    pub job_queue: Arc<JobQueue>,
    pub priority_queue: Arc<PriorityJobQueue>,
    pub worker_registry: Arc<WorkerRegistry>,
    pub job_repo: JobRepository,
    pub worker_repo: WorkerRepository,
    pub redis_conn: Option<ConnectionManager>,
}

impl SchedulerService {
    pub fn new(
        job_queue: Arc<JobQueue>,
        priority_queue: Arc<PriorityJobQueue>,
        worker_registry: Arc<WorkerRegistry>,
        pool: PgPool,
        redis_conn: Option<ConnectionManager>,
    ) -> Self {
        Self {
            job_queue,
            priority_queue,
            worker_registry,
            job_repo: JobRepository::new(pool.clone()),
            worker_repo: WorkerRepository::new(pool),
            redis_conn,
        }
    }

    pub async fn create_job(&self, req: CreateJobRequest) -> Result<JobResponse, AppError> {
        let priority = match req.priority.as_deref() {
            Some("critical") => Priority::Critical,
            Some("high") => Priority::High,
            Some("medium") => Priority::Medium,
            Some("low") => Priority::Low,
            Some(_) => return Err(AppError::BadRequest("Invalid priority".into())),
            None => Priority::Medium,
        };

        let mut job = Job::new(req.job_type, req.payload, priority.clone(), req.scheduled_at);

        if let Some(max_retries) = req.max_retries {
            job.max_retries = max_retries;
        }
        if let Some(delay) = req.retry_delay_seconds {
            job.retry_delay_seconds = delay;
        }

        job.status = JobStatus::Queued;
        job.updated_at = Utc::now();

        let is_high_priority = matches!(priority, Priority::Critical | Priority::High);
        let is_delayed = job.scheduled_at.is_some() && job.scheduled_at.unwrap() > Utc::now();

        if is_high_priority {
            if is_delayed {
                self.priority_queue.enqueue_delayed(job.clone()).await;
            } else {
                self.priority_queue.enqueue(job.clone()).await;
            }
        } else {
            if is_delayed {
                self.job_queue.enqueue_delayed(job.clone()).await;
            } else {
                self.job_queue.enqueue(job.clone()).await;
            }
        }

        if let Err(e) = self.job_repo.create(&job).await {
            log::error!("Failed to persist job: {}", e);
        }

        Ok(job_to_response(&job))
    }

    pub async fn get_job(&self, job_id: &Uuid) -> Result<JobResponse, AppError> {
        let job = self
            .job_repo
            .find_by_id(*job_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Job {} not found", job_id)))?;
        Ok(job_to_response(&job))
    }

    pub async fn list_jobs(&self) -> ListJobsResponse {
        match self.job_repo.list(100, 0).await {
            Ok(jobs) => {
                let total = jobs.len();
                ListJobsResponse {
                    jobs: jobs.iter().map(job_to_response).collect(),
                    total,
                }
            }
            Err(e) => {
                log::error!("Failed to list jobs: {}", e);
                ListJobsResponse {
                    jobs: Vec::new(),
                    total: 0,
                }
            }
        }
    }

    pub async fn cancel_job(&self, job_id: &Uuid) -> Result<JobResponse, AppError> {
        let job = self
            .job_repo
            .find_by_id(*job_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Job {} not found", job_id)))?;

        if job.status == JobStatus::Completed || job.status == JobStatus::Cancelled {
            return Err(AppError::BadRequest(
                "Job cannot be cancelled in its current state".into(),
            ));
        }

        self.job_repo
            .update_status(*job_id, &JobStatus::Cancelled, None)
            .await?;

        let mut updated = job;
        updated.status = JobStatus::Cancelled;
        updated.updated_at = Utc::now();
        Ok(job_to_response(&updated))
    }

    pub async fn submit_job_result(
        &self,
        job_id: Uuid,
        status: String,
        result: Option<serde_json::Value>,
        error: Option<String>,
    ) -> Result<(), AppError> {
        let job_status = JobStatus::from_str(&status)
            .ok_or_else(|| AppError::BadRequest(format!("Invalid status: {}", status)))?;

        let job = self
            .job_repo
            .find_by_id(job_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Job {} not found", job_id)))?;

        match job_status {
            JobStatus::Completed => {
                self.job_repo
                    .update_result(job_id, &job_status, result.as_ref(), None)
                    .await?;
                if let Some(worker_id) = job.assigned_worker {
                    self.worker_registry.complete_job(&worker_id).await;
                }
            }
            JobStatus::Failed => {
                self.job_repo
                    .update_result(job_id, &job_status, None, error.as_deref())
                    .await?;
                if let Some(worker_id) = job.assigned_worker {
                    self.worker_registry.complete_job(&worker_id).await;
                }
                handle_job_failure(self, job_id, error.unwrap_or_default()).await;
            }
            _ => {
                return Err(AppError::BadRequest(
                    "Only completed or failed status allowed".into(),
                ));
            }
        }

        Ok(())
    }

    pub async fn register_worker(&self, req: RegisterWorkerRequest) -> Worker {
        let worker = Worker::new(req.name, req.tags);
        self.worker_registry.register(worker.clone()).await;
        if let Err(e) = self.worker_repo.create(&worker).await {
            log::error!("Failed to persist worker: {}", e);
        }
        worker
    }

    pub async fn list_workers(&self) -> ListWorkersResponse {
        let workers = self.worker_registry.get_all().await;
        let worker_responses: Vec<WorkerStatusResponse> = workers
            .into_iter()
            .map(|w| WorkerStatusResponse {
                id: w.id,
                name: w.name,
                status: w.status.as_str().to_string(),
                current_job: w.current_job,
                tags: w.tags,
                last_heartbeat: w.last_heartbeat.to_rfc3339(),
                registered_at: w.registered_at.to_rfc3339(),
            })
            .collect();

        ListWorkersResponse {
            total: worker_responses.len(),
            workers: worker_responses,
        }
    }

    pub async fn process_heartbeat(&self, heartbeat: Heartbeat) {
        self.worker_registry.handle_heartbeat(&heartbeat).await;
        if let Err(e) = self.worker_repo.update_heartbeat(&heartbeat).await {
            log::error!("Failed to persist heartbeat: {}", e);
        }
    }

    pub async fn claim_job(&self, worker_id: Uuid) -> Result<Option<Job>, AppError> {
        let worker = self
            .worker_registry
            .get(&worker_id)
            .await
            .ok_or(AppError::NotFound(format!("Worker {} not found", worker_id)))?;

        if worker.status != shared::models::worker::WorkerStatus::Online {
            return Err(AppError::BadRequest("Worker is not available".into()));
        }

        let job = self.priority_queue.dequeue().await;
        let job = match job {
            Some(j) => Some(j),
            None => self.job_queue.dequeue().await,
        };

        match job {
            Some(job) => {
                self.worker_registry.assign_job(&worker.id, job.id).await;
                self.job_repo
                    .update_status(job.id, &JobStatus::Running, None)
                    .await
                    .ok();
                Ok(Some(job))
            }
            None => Ok(None),
        }
    }

    pub async fn get_metrics(&self) -> MetricsResponse {
        let workers_total = self.worker_registry.worker_count().await;
        let workers_online = self.worker_registry.get_online_workers().await.len();

        let jobs_pending = self.job_repo.count_by_status("pending").await.unwrap_or(0);
        let jobs_running = self.job_repo.count_by_status("running").await.unwrap_or(0);
        let jobs_completed = self.job_repo.count_by_status("completed").await.unwrap_or(0);
        let jobs_failed = self.job_repo.count_by_status("failed").await.unwrap_or(0);
        let queue_size = self.job_queue.len().await;

        MetricsResponse {
            workers_online,
            workers_total,
            jobs_pending,
            jobs_running,
            jobs_completed,
            jobs_failed,
            queue_size,
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    pub async fn list_dead_letter_jobs(&self) -> Result<ListJobsResponse, AppError> {
        let jobs = self.job_repo.find_by_status(&JobStatus::DeadLetter).await?;
        let total = jobs.len();
        Ok(ListJobsResponse {
            jobs: jobs.iter().map(job_to_response).collect(),
            total,
        })
    }

    pub async fn replay_dead_letter_job(&self, job_id: &Uuid) -> Result<JobResponse, AppError> {
        let job = self
            .job_repo
            .find_by_id(*job_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Job {} not found", job_id)))?;

        if job.status != JobStatus::DeadLetter {
            return Err(AppError::BadRequest(
                "Only dead letter jobs can be replayed".into(),
            ));
        }

        self.job_repo
            .update_status(*job_id, &JobStatus::Queued, None)
            .await?;

        let mut replayed = job;
        replayed.status = JobStatus::Queued;
        replayed.retry_count = 0;
        replayed.error_message = None;
        replayed.updated_at = Utc::now();

        self.job_queue.enqueue(replayed.clone()).await;

        Ok(job_to_response(&replayed))
    }

    pub async fn dispatch_next_job(&self) -> Result<Option<Job>, AppError> {
        let worker = self
            .worker_registry
            .get_idle_worker()
            .await
            .ok_or(AppError::WorkerOffline)?;

        let job = self.priority_queue.dequeue().await;
        let job = match job {
            Some(j) => Some(j),
            None => self.job_queue.dequeue().await,
        };

        match job {
            Some(job) => {
                self.worker_registry.assign_job(&worker.id, job.id).await;
                self.job_repo
                    .update_status(job.id, &JobStatus::Running, None)
                    .await
                    .ok();
                Ok(Some(job))
            }
            None => Ok(None),
        }
    }
}

fn job_to_response(job: &Job) -> JobResponse {
    JobResponse {
        id: job.id,
        job_type: job.job_type.clone(),
        payload: job.payload.clone(),
        status: job.status.as_str().to_string(),
        priority: job.priority.as_str().to_string(),
        max_retries: job.max_retries,
        retry_count: job.retry_count,
        scheduled_at: job.scheduled_at,
        started_at: job.started_at,
        completed_at: job.completed_at,
        assigned_worker: job.assigned_worker,
        result: job.result.clone(),
        error_message: job.error_message.clone(),
        created_at: job.created_at,
        updated_at: job.updated_at,
    }
}
