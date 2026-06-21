use std::fmt;

#[derive(Debug)]
pub enum WorkerError {
    NetworkError(String),
    JobExecutionError(String),
    SchedulerError(String),
    SerializationError(String),
    HeartbeatError(String),
}

impl fmt::Display for WorkerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkerError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            WorkerError::JobExecutionError(msg) => write!(f, "Job execution error: {}", msg),
            WorkerError::SchedulerError(msg) => write!(f, "Scheduler error: {}", msg),
            WorkerError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            WorkerError::HeartbeatError(msg) => write!(f, "Heartbeat error: {}", msg),
        }
    }
}

impl std::error::Error for WorkerError {}

impl From<reqwest::Error> for WorkerError {
    fn from(err: reqwest::Error) -> Self {
        WorkerError::NetworkError(err.to_string())
    }
}

impl From<serde_json::Error> for WorkerError {
    fn from(err: serde_json::Error) -> Self {
        WorkerError::SerializationError(err.to_string())
    }
}
