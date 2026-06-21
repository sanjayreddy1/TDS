use crate::errors::worker_error::WorkerError;
use serde_json::Value;

pub struct DataJob {
    #[allow(dead_code)]
    query: Option<String>,
    dataset: Option<String>,
    operation: Option<String>,
}

impl DataJob {
    pub fn new(payload: &Value) -> Self {
        Self {
            query: payload.get("query").and_then(|v| v.as_str().map(String::from)),
            dataset: payload.get("dataset").and_then(|v| v.as_str().map(String::from)),
            operation: payload.get("operation").and_then(|v| v.as_str().map(String::from)),
        }
    }

    pub async fn execute(&self) -> Result<Value, WorkerError> {
        tokio::time::sleep(tokio::time::Duration::from_millis(1200)).await;

        let operation = self.operation.as_deref().unwrap_or("process");
        let dataset = self.dataset.as_deref().unwrap_or("default");

        Ok(serde_json::json!({
            "status": "processed",
            "operation": operation,
            "dataset": dataset,
            "records_affected": 1000,
            "duration_ms": 1200,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        }))
    }
}
