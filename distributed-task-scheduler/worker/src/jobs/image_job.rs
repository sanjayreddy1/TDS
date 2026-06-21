use crate::errors::worker_error::WorkerError;
use serde_json::Value;

pub struct ImageJob {
    image_url: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    format: Option<String>,
}

impl ImageJob {
    pub fn new(payload: &Value) -> Self {
        Self {
            image_url: payload.get("image_url").and_then(|v| v.as_str().map(String::from)),
            width: payload.get("width").and_then(|v| v.as_u64().map(|n| n as u32)),
            height: payload.get("height").and_then(|v| v.as_u64().map(|n| n as u32)),
            format: payload.get("format").and_then(|v| v.as_str().map(String::from)),
        }
    }

    pub async fn execute(&self) -> Result<Value, WorkerError> {
        tokio::time::sleep(tokio::time::Duration::from_millis(800)).await;

        let url = self.image_url.as_deref().unwrap_or("unknown");
        let width = self.width.unwrap_or(1920);
        let height = self.height.unwrap_or(1080);
        let format = self.format.as_deref().unwrap_or("png");

        Ok(serde_json::json!({
            "status": "resized",
            "original": url,
            "width": width,
            "height": height,
            "format": format,
            "size_bytes": width * height * 4,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        }))
    }
}
