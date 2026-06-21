use std::fmt;

#[derive(Debug)]
pub enum SdkError {
    HttpError(String),
    ApiError { status: u16, message: String },
    SerializationError(String),
    JobNotFound(String),
    InvalidPriority(String),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SdkError::HttpError(msg) => write!(f, "HTTP error: {}", msg),
            SdkError::ApiError { status, message } => {
                write!(f, "API error ({}): {}", status, message)
            }
            SdkError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            SdkError::JobNotFound(id) => write!(f, "Job not found: {}", id),
            SdkError::InvalidPriority(p) => write!(f, "Invalid priority: {}", p),
        }
    }
}

impl std::error::Error for SdkError {}

impl From<reqwest::Error> for SdkError {
    fn from(err: reqwest::Error) -> Self {
        SdkError::HttpError(err.to_string())
    }
}

impl From<serde_json::Error> for SdkError {
    fn from(err: serde_json::Error) -> Self {
        SdkError::SerializationError(err.to_string())
    }
}
