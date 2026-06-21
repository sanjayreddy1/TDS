use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerStatusResponse {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub current_job: Option<Uuid>,
    pub tags: Vec<String>,
    pub last_heartbeat: String,
    pub registered_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ListWorkersResponse {
    pub workers: Vec<WorkerStatusResponse>,
    pub total: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterWorkerRequest {
    pub name: String,
    pub tags: Vec<String>,
}
