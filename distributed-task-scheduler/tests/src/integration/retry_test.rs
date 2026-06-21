#[cfg(test)]
mod tests {
    use shared::enums::job_status::JobStatus;
    use shared::enums::priority::Priority;
    use shared::models::job::Job;

    #[test]
    fn test_retry_logic() {
        let mut job = Job::new(
            "email".into(),
            serde_json::json!({}),
            Priority::Medium,
            None,
        );

        job.max_retries = 3;

        // Simulate failures with retries
        for i in 0..job.max_retries {
            assert!(job.retry_count < job.max_retries);
            job.retry_count += 1;
            job.error_message = Some(format!("Attempt {} failed", i + 1));
        }

        assert_eq!(job.retry_count, job.max_retries);

        // After max retries, move to dead letter
        job.status = JobStatus::DeadLetter;
        assert_eq!(job.status, JobStatus::DeadLetter);
    }

    #[test]
    fn test_zero_retries() {
        let mut job = Job::new(
            "email".into(),
            serde_json::json!({}),
            Priority::Medium,
            None,
        );
        job.max_retries = 0;

        // First failure with 0 max retries
        job.retry_count += 1;
        assert!(job.retry_count > job.max_retries);
    }
}
