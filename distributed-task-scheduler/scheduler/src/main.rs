#![allow(dead_code)]

mod config;
mod api;
mod controllers;
mod services;
mod queue;
mod worker_manager;
mod database;
mod models;
mod repository;
mod middleware;
mod errors;
mod utils;

use actix_web::{web, App, HttpServer, middleware as actix_middleware};
use actix_cors::Cors;
use log::info;
use std::sync::Arc;

use config::settings::Settings;
use database::postgres::create_pool;
use database::redis::create_redis_client;
use middleware::auth::AuthMiddleware;
use queue::job_queue::JobQueue;
use queue::priority_queue::PriorityJobQueue;
use services::scheduler_service::SchedulerService;
use services::dispatch_service::start_dispatch_loop;
use services::retry_service::start_retry_processor;
use worker_manager::worker_registry::WorkerRegistry;
use worker_manager::heartbeat::start_heartbeat_monitor;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    let settings = Arc::new(Settings::from_env());
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(&settings.log_level)).init();

    info!("Starting Distributed Task Scheduler v{}", env!("CARGO_PKG_VERSION"));

    let pool = create_pool(&settings.database_url).await;
    let redis_conn = match create_redis_client(&settings.redis_url).await {
        Ok(conn) => {
            info!("Connected to Redis");
            Some(conn)
        }
        Err(e) => {
            log::warn!("Failed to connect to Redis (continuing without): {}", e);
            None
        }
    };

    let job_queue = Arc::new(JobQueue::new());
    let priority_queue = Arc::new(PriorityJobQueue::new());
    let worker_registry = Arc::new(WorkerRegistry::new());

    let scheduler_service = Arc::new(SchedulerService::new(
        job_queue.clone(),
        priority_queue.clone(),
        worker_registry.clone(),
        pool,
        redis_conn,
    ));

    start_heartbeat_monitor(worker_registry.clone(), settings.clone());
    start_dispatch_loop(scheduler_service.clone());
    start_retry_processor(scheduler_service.clone());

    let bind_addr = format!("{}:{}", settings.host, settings.port);
    info!("Scheduler listening on {}", bind_addr);

    let srv = scheduler_service.clone();

    HttpServer::new(move || {
        let cors = Cors::permissive();
        let auth = AuthMiddleware::new(settings.jwt_secret.clone());

        App::new()
            .wrap(cors)
            .wrap(actix_middleware::Logger::default())
            .wrap(auth)
            .app_data(web::Data::new(srv.clone()))
            .service(
                web::scope("/api/v1")
                    .configure(api::job_routes::configure)
                    .configure(api::health_routes::configure)
                    .configure(api::metrics_routes::configure),
            )
            .configure(api::dashboard_routes::configure)
    })
    .bind(&bind_addr)?
    .run()
    .await
}
