use crate::errors::worker_error::WorkerError;
use crate::networking::scheduler_client::SchedulerClient;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

pub struct ResultSender {
    client: Arc<RwLock<SchedulerClient>>,
}

impl ResultSender {
    pub fn new(client: Arc<RwLock<SchedulerClient>>) -> Self {
        Self { client }
    }

    pub async fn send_success(
        &self,
        job_id: Uuid,
        result: serde_json::Value,
    ) -> Result<(), WorkerError> {
        let client = self.client.read().await;
        client
            .submit_result(job_id, "completed", Some(result), None)
            .await
    }

    pub async fn send_failure(
        &self,
        job_id: Uuid,
        error: &str,
    ) -> Result<(), WorkerError> {
        let client = self.client.read().await;
        client
            .submit_result(job_id, "failed", None, Some(error))
            .await
    }
}
