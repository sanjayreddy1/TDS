use crate::errors::worker_error::WorkerError;
use serde_json::Value;

pub struct EmailJob {
    to: Option<String>,
    subject: Option<String>,
    #[allow(dead_code)]
    body: Option<String>,
}

impl EmailJob {
    pub fn new(payload: &Value) -> Self {
        Self {
            to: payload.get("to").and_then(|v| v.as_str().map(String::from)),
            subject: payload.get("subject").and_then(|v| v.as_str().map(String::from)),
            body: payload.get("body").and_then(|v| v.as_str().map(String::from)),
        }
    }

    pub async fn execute(&self) -> Result<Value, WorkerError> {
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let to = self.to.as_deref().unwrap_or("unknown");
        let subject = self.subject.as_deref().unwrap_or("No Subject");

        Ok(serde_json::json!({
            "status": "sent",
            "to": to,
            "subject": subject,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        }))
    }
}
