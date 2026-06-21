use chrono::{DateTime, Utc};

pub fn now_utc() -> DateTime<Utc> {
    Utc::now()
}

pub fn is_expired(timestamp: &DateTime<Utc>, timeout_seconds: u64) -> bool {
    let elapsed = Utc::now().signed_duration_since(*timestamp);
    elapsed.num_seconds() > timeout_seconds as i64
}
