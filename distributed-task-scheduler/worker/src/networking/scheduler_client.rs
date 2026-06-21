use crate::errors::worker_error::WorkerError;
use shared::dto::worker_status::RegisterWorkerRequest;
use shared::models::heartbeat::Heartbeat;
use uuid::Uuid;

pub struct SchedulerClient {
    base_url: String,
    client: reqwest::Client,
    worker_id: Option<Uuid>,
}

impl SchedulerClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client: reqwest::Client::new(),
            worker_id: None,
        }
    }

    pub fn set_worker_id(&mut self, id: Uuid) {
        self.worker_id = Some(id);
    }

    pub async fn register_worker(&self, name: &str, tags: &[String]) -> Result<serde_json::Value, WorkerError> {
        let req = RegisterWorkerRequest {
            name: name.to_string(),
            tags: tags.to_vec(),
        };

        let resp = self
            .client
            .post(format!("{}/api/v1/workers", self.base_url))
            .json(&req)
            .send()
            .await?;

        if resp.status().is_success() {
            let body: serde_json::Value = resp.json().await?;
            Ok(body)
        } else {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            Err(WorkerError::SchedulerError(format!("Registration failed ({}): {}", status, text)))
        }
    }

    pub async fn send_heartbeat(&self, heartbeat: &Heartbeat) -> Result<(), WorkerError> {
        let resp = self
            .client
            .post(format!("{}/api/v1/heartbeat", self.base_url))
            .json(heartbeat)
            .send()
            .await?;

        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status();
            Err(WorkerError::HeartbeatError(format!("Heartbeat failed ({}))", status)))
        }
    }

    pub async fn claim_job(&self) -> Result<Option<shared::models::job::Job>, WorkerError> {
        let worker_id = self.worker_id.ok_or_else(|| {
            WorkerError::SchedulerError("Worker not registered".into())
        })?;

        let resp = self
            .client
            .post(format!("{}/api/v1/jobs/claim", self.base_url))
            .json(&serde_json::json!({"worker_id": worker_id}))
            .send()
            .await?;

        if resp.status().is_success() {
            let body: serde_json::Value = resp.json().await?;
            if body["job"].is_null() {
                Ok(None)
            } else {
                let job: shared::models::job::Job = serde_json::from_value(body["job"].clone())?;
                Ok(Some(job))
            }
        } else {
            Ok(None)
        }
    }

    pub async fn fetch_job(&self) -> Result<Option<shared::models::job::Job>, WorkerError> {
        self.claim_job().await
    }

    pub async fn submit_result(
        &self,
        job_id: Uuid,
        status: &str,
        result: Option<serde_json::Value>,
        error: Option<&str>,
    ) -> Result<(), WorkerError> {
        let body = serde_json::json!({
            "status": status,
            "result": result,
            "error": error,
        });

        let resp = self
            .client
            .post(format!("{}/api/v1/jobs/{}/result", self.base_url, job_id))
            .json(&body)
            .send()
            .await?;

        if resp.status().is_success() {
            Ok(())
        } else {
            Err(WorkerError::SchedulerError(format!("Failed to submit result: {}", resp.status())))
        }
    }
}
