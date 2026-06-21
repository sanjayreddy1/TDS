use std::env;

#[derive(Debug, Clone)]
pub struct WorkerSettings {
    pub scheduler_url: String,
    pub worker_name: String,
    pub worker_tags: Vec<String>,
    pub heartbeat_interval_seconds: u64,
    pub max_jobs_per_worker: u32,
    pub log_level: String,
}

impl WorkerSettings {
    pub fn from_env() -> Self {
        Self {
            scheduler_url: env::var("SCHEDULER_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8080".into()),
            worker_name: env::var("WORKER_NAME").unwrap_or_else(|_| {
                format!(
                    "worker-{}",
                    uuid::Uuid::new_v4()
                        .to_string()
                        .split('-')
                        .next()
                        .unwrap_or("unknown")
                )
            }),
            worker_tags: env::var("WORKER_TAGS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            heartbeat_interval_seconds: env::var("HEARTBEAT_INTERVAL_SECONDS")
                .unwrap_or_else(|_| "5".into())
                .parse()
                .expect("HEARTBEAT_INTERVAL_SECONDS must be a number"),
            max_jobs_per_worker: env::var("MAX_JOBS_PER_WORKER")
                .unwrap_or_else(|_| "5".into())
                .parse()
                .expect("MAX_JOBS_PER_WORKER must be a number"),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".into()),
        }
    }
}
