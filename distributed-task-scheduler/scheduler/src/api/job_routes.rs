use crate::controllers::job_controller::JobController;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/jobs", web::post().to(JobController::create_job))
            .route("/jobs", web::get().to(JobController::list_jobs))
            .route("/jobs/claim", web::post().to(JobController::claim_job))
            .route("/jobs/{id}", web::get().to(JobController::get_job))
            .route(
                "/jobs/{id}/cancel",
                web::post().to(JobController::cancel_job),
            )
            .route(
                "/jobs/{id}/result",
                web::post().to(JobController::submit_result),
            )
            .route("/workers", web::post().to(JobController::register_worker))
            .route("/workers", web::get().to(JobController::list_workers))
            .route("/heartbeat", web::post().to(JobController::heartbeat))
            .route(
                "/jobs/dead-letter",
                web::get().to(JobController::list_dead_letter),
            )
            .route(
                "/jobs/dead-letter/{id}/replay",
                web::post().to(JobController::replay_dead_letter),
            ),
    );
}
