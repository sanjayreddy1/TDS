pub const DEFAULT_MAX_RETRIES: u32 = 3;
pub const DEFAULT_RETRY_DELAY_SECONDS: u64 = 10;
pub const HEARTBEAT_INTERVAL_SECONDS: u64 = 5;
pub const WORKER_TIMEOUT_SECONDS: u64 = 15;
pub const MAX_QUEUE_SIZE: usize = 10_000;
pub const DEAD_LETTER_EXCHANGE: &str = "dead_letter";

pub const JOB_TYPE_EMAIL: &str = "email";
pub const JOB_TYPE_IMAGE: &str = "image";
pub const JOB_TYPE_DATA: &str = "data";
pub const JOB_TYPE_REPORT: &str = "report";
pub const JOB_TYPE_BACKUP: &str = "backup";

pub const API_PREFIX: &str = "/api/v1";
pub const DEFAULT_PAGE_SIZE: usize = 20;
