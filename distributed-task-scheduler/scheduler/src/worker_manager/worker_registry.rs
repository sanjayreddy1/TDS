use chrono::Utc;
use shared::models::heartbeat::Heartbeat;
use shared::models::worker::{Worker, WorkerStatus};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone)]
pub struct WorkerRegistry {
    workers: Arc<RwLock<HashMap<Uuid, Worker>>>,
}

impl WorkerRegistry {
    pub fn new() -> Self {
        Self {
            workers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn register(&self, worker: Worker) {
        let mut workers = self.workers.write().await;
        workers.insert(worker.id, worker);
    }

    pub async fn get(&self, id: &Uuid) -> Option<Worker> {
        let workers = self.workers.read().await;
        workers.get(id).cloned()
    }

    pub async fn update_status(&self, id: &Uuid, status: WorkerStatus) {
        let mut workers = self.workers.write().await;
        if let Some(worker) = workers.get_mut(id) {
            worker.status = status;
        }
    }

    pub async fn update_heartbeat(&self, id: &Uuid) {
        let mut workers = self.workers.write().await;
        if let Some(worker) = workers.get_mut(id) {
            worker.last_heartbeat = Utc::now();
        }
    }

    pub async fn assign_job(&self, id: &Uuid, job_id: Uuid) {
        let mut workers = self.workers.write().await;
        if let Some(worker) = workers.get_mut(id) {
            worker.current_job = Some(job_id);
            worker.status = WorkerStatus::Busy;
        }
    }

    pub async fn complete_job(&self, id: &Uuid) {
        let mut workers = self.workers.write().await;
        if let Some(worker) = workers.get_mut(id) {
            worker.current_job = None;
            worker.status = WorkerStatus::Online;
        }
    }

    pub async fn get_online_workers(&self) -> Vec<Worker> {
        let workers = self.workers.read().await;
        workers
            .values()
            .filter(|w| w.status == WorkerStatus::Online)
            .cloned()
            .collect()
    }

    pub async fn get_idle_worker(&self) -> Option<Worker> {
        let workers = self.workers.read().await;
        workers
            .values()
            .find(|w| w.status == WorkerStatus::Online && w.current_job.is_none())
            .cloned()
    }

    pub async fn get_all(&self) -> Vec<Worker> {
        let workers = self.workers.read().await;
        workers.values().cloned().collect()
    }

    pub async fn remove_dead_workers(&self, timeout_seconds: u64) -> Vec<Uuid> {
        let mut workers = self.workers.write().await;
        let now = Utc::now();
        let mut dead = Vec::new();

        workers.retain(|id, worker| {
            let elapsed = now.signed_duration_since(worker.last_heartbeat);
            if elapsed.num_seconds() > timeout_seconds as i64 {
                dead.push(*id);
                false
            } else {
                true
            }
        });

        dead
    }

    pub async fn handle_heartbeat(&self, heartbeat: &Heartbeat) {
        let mut workers = self.workers.write().await;
        if let Some(worker) = workers.get_mut(&heartbeat.worker_id) {
            worker.last_heartbeat = heartbeat.timestamp;
            worker.status = WorkerStatus::from_str(&heartbeat.status).unwrap_or(WorkerStatus::Online);
            worker.current_job = heartbeat.current_job;
        }
    }

    pub async fn worker_count(&self) -> usize {
        let workers = self.workers.read().await;
        workers.len()
    }
}
