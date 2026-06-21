use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Heartbeat {
    pub worker_id: Uuid,
    pub worker_name: String,
    pub status: String,
    pub current_job: Option<Uuid>,
    pub timestamp: DateTime<Utc>,
}

impl Heartbeat {
    pub fn new(
        worker_id: Uuid,
        worker_name: String,
        status: String,
        current_job: Option<Uuid>,
    ) -> Self {
        Self {
            worker_id,
            worker_name,
            status,
            current_job,
            timestamp: Utc::now(),
        }
    }
}
