use crate::errors::SdkError;
use crate::models::*;
use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

pub struct SchedulerClient {
    base_url: String,
    api_key: Option<String>,
    client: reqwest::Client,
}

impl SchedulerClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: None,
            client: reqwest::Client::new(),
        }
    }

    pub fn with_api_key(base_url: &str, api_key: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: Some(api_key.to_string()),
            client: reqwest::Client::new(),
        }
    }

    fn headers(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(ref key) = self.api_key {
            headers.insert(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {}", key).parse().unwrap(),
            );
        }
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            "application/json".parse().unwrap(),
        );
        headers
    }

    pub async fn create_job(
        &self,
        job_type: &str,
        payload: Value,
        priority: Option<&str>,
        scheduled_at: Option<DateTime<Utc>>,
    ) -> Result<JobResponse, SdkError> {
        let req = CreateJobRequest {
            job_type: job_type.to_string(),
            payload,
            priority: priority.map(|s| s.to_string()),
            scheduled_at,
            max_retries: None,
            retry_delay_seconds: None,
        };

        let resp = self
            .client
            .post(format!("{}/api/v1/jobs", self.base_url))
            .headers(self.headers())
            .json(&req)
            .send()
            .await?;

        if resp.status().is_success() {
            let job: JobResponse = resp.json().await?;
            Ok(job)
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn get_job(&self, job_id: Uuid) -> Result<JobResponse, SdkError> {
        let resp = self
            .client
            .get(format!("{}/api/v1/jobs/{}", self.base_url, job_id))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let job: JobResponse = resp.json().await?;
            Ok(job)
        } else if resp.status().as_u16() == 404 {
            Err(SdkError::JobNotFound(job_id.to_string()))
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn list_jobs(&self) -> Result<ListJobsResponse, SdkError> {
        let resp = self
            .client
            .get(format!("{}/api/v1/jobs", self.base_url))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let list: ListJobsResponse = resp.json().await?;
            Ok(list)
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn cancel_job(&self, job_id: Uuid) -> Result<JobResponse, SdkError> {
        let resp = self
            .client
            .post(format!("{}/api/v1/jobs/{}/cancel", self.base_url, job_id))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let job: JobResponse = resp.json().await?;
            Ok(job)
        } else if resp.status().as_u16() == 404 {
            Err(SdkError::JobNotFound(job_id.to_string()))
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn claim_job(&self, worker_id: Uuid) -> Result<Option<JobResponse>, SdkError> {
        let resp = self
            .client
            .post(format!("{}/api/v1/jobs/claim", self.base_url))
            .headers(self.headers())
            .json(&serde_json::json!({"worker_id": worker_id}))
            .send()
            .await?;

        if resp.status().is_success() {
            let body: Value = resp.json().await?;
            if body["job"].is_null() {
                Ok(None)
            } else {
                let job: JobResponse = serde_json::from_value(body["job"].clone())?;
                Ok(Some(job))
            }
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn submit_result(
        &self,
        job_id: Uuid,
        status: &str,
        result: Option<Value>,
        error: Option<&str>,
    ) -> Result<(), SdkError> {
        let body = serde_json::json!({
            "status": status,
            "result": result,
            "error": error,
        });

        let resp = self
            .client
            .post(format!("{}/api/v1/jobs/{}/result", self.base_url, job_id))
            .headers(self.headers())
            .json(&body)
            .send()
            .await?;

        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status().as_u16();
            Err(SdkError::ApiError { status, message: "Failed to submit result".into() })
        }
    }

    pub async fn list_workers(&self) -> Result<ListWorkersResponse, SdkError> {
        let resp = self
            .client
            .get(format!("{}/api/v1/workers", self.base_url))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let list: ListWorkersResponse = resp.json().await?;
            Ok(list)
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn health_check(&self) -> Result<Value, SdkError> {
        let resp = self
            .client
            .get(format!("{}/api/v1/health", self.base_url))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let body: Value = resp.json().await?;
            Ok(body)
        } else {
            let status = resp.status().as_u16();
            Err(SdkError::ApiError {
                status,
                message: "Health check failed".into(),
            })
        }
    }

    pub async fn list_dead_letter_jobs(&self) -> Result<ListJobsResponse, SdkError> {
        let resp = self
            .client
            .get(format!("{}/api/v1/jobs/dead-letter", self.base_url))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let list: ListJobsResponse = resp.json().await?;
            Ok(list)
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn replay_dead_letter_job(&self, job_id: Uuid) -> Result<JobResponse, SdkError> {
        let resp = self
            .client
            .post(format!("{}/api/v1/jobs/dead-letter/{}/replay", self.base_url, job_id))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let job: JobResponse = resp.json().await?;
            Ok(job)
        } else {
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or_default();
            let message = body["message"].as_str().unwrap_or("Unknown error").to_string();
            Err(SdkError::ApiError { status, message })
        }
    }

    pub async fn get_metrics(&self) -> Result<Value, SdkError> {
        let resp = self
            .client
            .get(format!("{}/api/v1/metrics", self.base_url))
            .headers(self.headers())
            .send()
            .await?;

        if resp.status().is_success() {
            let body: Value = resp.json().await?;
            Ok(body)
        } else {
            let status = resp.status().as_u16();
            Err(SdkError::ApiError {
                status,
                message: "Metrics request failed".into(),
            })
        }
    }
}
