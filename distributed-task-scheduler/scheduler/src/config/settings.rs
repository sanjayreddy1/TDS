use std::env;

#[derive(Debug, Clone)]
pub struct Settings {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
    pub worker_timeout_seconds: u64,
    pub heartbeat_interval_seconds: u64,
    pub max_retries: u32,
    pub retry_delay_seconds: u64,
    pub log_level: String,
}

impl Settings {
    pub fn from_env() -> Self {
        Self {
            host: env::var("SCHEDULER_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: env::var("SCHEDULER_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .expect("SCHEDULER_PORT must be a number"),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            redis_url: env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".into()),
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "change-me-in-production".into()),
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".into())
                .parse()
                .expect("JWT_EXPIRY_HOURS must be a number"),
            worker_timeout_seconds: env::var("WORKER_TIMEOUT_SECONDS")
                .unwrap_or_else(|_| "15".into())
                .parse()
                .expect("WORKER_TIMEOUT_SECONDS must be a number"),
            heartbeat_interval_seconds: env::var("HEARTBEAT_INTERVAL_SECONDS")
                .unwrap_or_else(|_| "5".into())
                .parse()
                .expect("HEARTBEAT_INTERVAL_SECONDS must be a number"),
            max_retries: env::var("MAX_RETRIES")
                .unwrap_or_else(|_| "3".into())
                .parse()
                .expect("MAX_RETRIES must be a number"),
            retry_delay_seconds: env::var("RETRY_DELAY_SECONDS")
                .unwrap_or_else(|_| "10".into())
                .parse()
                .expect("RETRY_DELAY_SECONDS must be a number"),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".into()),
        }
    }
}
