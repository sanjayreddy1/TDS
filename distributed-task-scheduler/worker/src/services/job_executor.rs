use crate::errors::worker_error::WorkerError;
use crate::jobs::email_job::EmailJob;
use crate::jobs::image_job::ImageJob;
use crate::jobs::data_job::DataJob;
use log::{error, info};
use shared::models::job::Job;

pub enum ExecutableJob {
    Email(EmailJob),
    Image(ImageJob),
    Data(DataJob),
}

impl ExecutableJob {
    pub async fn execute(&self) -> Result<serde_json::Value, WorkerError> {
        match self {
            ExecutableJob::Email(job) => job.execute().await,
            ExecutableJob::Image(job) => job.execute().await,
            ExecutableJob::Data(job) => job.execute().await,
        }
    }
}

pub struct JobExecutor;

impl JobExecutor {
    pub fn new() -> Self {
        Self
    }

    pub fn resolve_job(job: &Job) -> Result<ExecutableJob, WorkerError> {
        match job.job_type.as_str() {
            "email" => Ok(ExecutableJob::Email(EmailJob::new(&job.payload))),
            "image" => Ok(ExecutableJob::Image(ImageJob::new(&job.payload))),
            "data" => Ok(ExecutableJob::Data(DataJob::new(&job.payload))),
            job_type => Err(WorkerError::JobExecutionError(format!(
                "Unknown job type: {}",
                job_type
            ))),
        }
    }

    pub async fn run_job(&self, job: &Job) -> Result<serde_json::Value, WorkerError> {
        info!("Starting job {} of type {}", job.id, job.job_type);

        let executable = JobExecutor::resolve_job(job)?;
        let result = executable.execute().await;

        match &result {
            Ok(_val) => info!("Job {} completed successfully", job.id),
            Err(e) => error!("Job {} failed: {}", job.id, e),
        }

        result
    }
}
