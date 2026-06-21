use actix_web::{web, HttpResponse};
use serde::Serialize;
use std::sync::Arc;
use crate::services::scheduler_service::SchedulerService;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub workers_online: usize,
    pub workers_total: usize,
    pub version: String,
}

pub async fn health(
    service: web::Data<Arc<SchedulerService>>,
) -> HttpResponse {
    let workers_total = service.worker_registry.worker_count().await;
    let workers_online = service.worker_registry.get_online_workers().await.len();

    HttpResponse::Ok().json(HealthResponse {
        status: "healthy".into(),
        workers_online,
        workers_total,
        version: env!("CARGO_PKG_VERSION").into(),
    })
}

pub async fn ping() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({"status": "pong"}))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/health", web::get().to(health))
            .route("/ping", web::get().to(ping)),
    );
}
