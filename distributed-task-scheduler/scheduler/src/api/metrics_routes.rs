use crate::services::scheduler_service::SchedulerService;
use actix_web::{web, HttpResponse};
use std::sync::Arc;

pub async fn metrics(service: web::Data<Arc<SchedulerService>>) -> HttpResponse {
    let metrics = service.get_metrics().await;
    HttpResponse::Ok().json(metrics)
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("").route("/metrics", web::get().to(metrics)));
}
