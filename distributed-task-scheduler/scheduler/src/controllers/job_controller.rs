use crate::errors::app_error::AppError;
use crate::services::scheduler_service::SchedulerService;
use actix_web::{web, HttpResponse};
use shared::dto::create_job::CreateJobRequest;
use shared::dto::worker_status::RegisterWorkerRequest;
use shared::models::heartbeat::Heartbeat;
use shared::models::job::Job;
use std::sync::Arc;

fn job_to_response_value(job: &Job) -> serde_json::Value {
    serde_json::json!({
        "id": job.id,
        "job_type": job.job_type,
        "payload": job.payload,
        "status": job.status.as_str(),
        "priority": job.priority.as_str(),
        "max_retries": job.max_retries,
        "retry_count": job.retry_count,
        "retry_delay_seconds": job.retry_delay_seconds,
        "scheduled_at": job.scheduled_at,
        "started_at": job.started_at,
        "completed_at": job.completed_at,
        "assigned_worker": job.assigned_worker,
        "result": job.result,
        "error_message": job.error_message,
        "created_at": job.created_at,
        "updated_at": job.updated_at,
    })
}

pub struct JobController {
    service: Arc<SchedulerService>,
}

impl JobController {
    pub fn new(service: Arc<SchedulerService>) -> Self {
        Self { service }
    }

    pub async fn create_job(
        service: web::Data<Arc<SchedulerService>>,
        body: web::Json<CreateJobRequest>,
    ) -> Result<HttpResponse, AppError> {
        let response = service.create_job(body.into_inner()).await?;
        Ok(HttpResponse::Created().json(response))
    }

    pub async fn get_job(
        service: web::Data<Arc<SchedulerService>>,
        path: web::Path<uuid::Uuid>,
    ) -> Result<HttpResponse, AppError> {
        let job_id = path.into_inner();
        let response = service.get_job(&job_id).await?;
        Ok(HttpResponse::Ok().json(response))
    }

    pub async fn list_jobs(
        service: web::Data<Arc<SchedulerService>>,
    ) -> HttpResponse {
        let response = service.list_jobs().await;
        HttpResponse::Ok().json(response)
    }

    pub async fn cancel_job(
        service: web::Data<Arc<SchedulerService>>,
        path: web::Path<uuid::Uuid>,
    ) -> Result<HttpResponse, AppError> {
        let job_id = path.into_inner();
        let response = service.cancel_job(&job_id).await?;
        Ok(HttpResponse::Ok().json(response))
    }

    pub async fn register_worker(
        service: web::Data<Arc<SchedulerService>>,
        body: web::Json<RegisterWorkerRequest>,
    ) -> HttpResponse {
        let worker = service.register_worker(body.into_inner()).await;
        HttpResponse::Created().json(serde_json::json!({
            "id": worker.id,
            "name": worker.name,
            "status": worker.status.as_str(),
            "tags": worker.tags,
        }))
    }

    pub async fn list_workers(
        service: web::Data<Arc<SchedulerService>>,
    ) -> HttpResponse {
        let response = service.list_workers().await;
        HttpResponse::Ok().json(response)
    }

    pub async fn claim_job(
        service: web::Data<Arc<SchedulerService>>,
        body: web::Json<serde_json::Value>,
    ) -> Result<HttpResponse, AppError> {
        let worker_id_str = body.get("worker_id").and_then(|v| v.as_str()).unwrap_or("");
        let worker_id = uuid::Uuid::parse_str(worker_id_str)
            .map_err(|_| AppError::BadRequest("Invalid worker_id".into()))?;

        match service.claim_job(worker_id).await? {
            Some(job) => Ok(HttpResponse::Ok().json(job_to_response_value(&job))),
            None => Ok(HttpResponse::Ok().json(serde_json::json!({"job": null}))),
        }
    }

    pub async fn submit_result(
        service: web::Data<Arc<SchedulerService>>,
        path: web::Path<uuid::Uuid>,
        body: web::Json<serde_json::Value>,
    ) -> Result<HttpResponse, AppError> {
        let job_id = path.into_inner();
        let status = body.get("status").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let result = body.get("result").cloned();
        let error = body.get("error").and_then(|v| v.as_str()).map(String::from);

        service
            .submit_job_result(job_id, status, result, error)
            .await?;
        Ok(HttpResponse::Ok().json(serde_json::json!({"status": "ok"})))
    }

    pub async fn heartbeat(
        service: web::Data<Arc<SchedulerService>>,
        body: web::Json<Heartbeat>,
    ) -> HttpResponse {
        service.process_heartbeat(body.into_inner()).await;
        HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
    }

    pub async fn list_dead_letter(
        service: web::Data<Arc<SchedulerService>>,
    ) -> Result<HttpResponse, AppError> {
        let response = service.list_dead_letter_jobs().await?;
        Ok(HttpResponse::Ok().json(response))
    }

    pub async fn replay_dead_letter(
        service: web::Data<Arc<SchedulerService>>,
        path: web::Path<uuid::Uuid>,
    ) -> Result<HttpResponse, AppError> {
        let job_id = path.into_inner();
        let response = service.replay_dead_letter_job(&job_id).await?;
        Ok(HttpResponse::Ok().json(response))
    }
}
