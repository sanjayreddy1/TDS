#[cfg(test)]
mod tests {
    use shared::dto::create_job::CreateJobRequest;
    use shared::enums::job_status::JobStatus;
    use shared::enums::priority::Priority;
    use shared::models::heartbeat::Heartbeat;
    use shared::models::job::Job;
    use shared::models::worker::Worker;
    use uuid::Uuid;

    #[test]
    fn test_create_job() {
        let job = Job::new(
            "email".into(),
            serde_json::json!({"to": "test@example.com"}),
            Priority::High,
            None,
        );

        assert_eq!(job.job_type, "email");
        assert_eq!(job.status, JobStatus::Pending);
        assert_eq!(job.priority, Priority::High);
        assert_eq!(job.retry_count, 0);
        assert_eq!(job.max_retries, 3);
    }

    #[test]
    fn test_job_status_transition() {
        let mut job = Job::new("test".into(), serde_json::json!({}), Priority::Medium, None);

        assert_eq!(job.status, JobStatus::Pending);

        job.status = JobStatus::Queued;
        assert_eq!(job.status, JobStatus::Queued);

        job.status = JobStatus::Running;
        assert_eq!(job.status, JobStatus::Running);

        job.status = JobStatus::Completed;
        assert_eq!(job.status, JobStatus::Completed);
    }

    #[test]
    fn test_priority_ordering() {
        assert!(Priority::Critical > Priority::High);
        assert!(Priority::High > Priority::Medium);
        assert!(Priority::Medium > Priority::Low);
    }

    #[test]
    fn test_job_retry_limit() {
        let mut job = Job::new("test".into(), serde_json::json!({}), Priority::Low, None);

        assert_eq!(job.retry_count, 0);

        job.retry_count += 1;
        assert_eq!(job.retry_count, 1);

        job.retry_count = job.max_retries;
        assert_eq!(job.retry_count, job.max_retries);
    }

    #[test]
    fn test_create_job_request_serialization() {
        let req = CreateJobRequest {
            job_type: "email".into(),
            payload: serde_json::json!({"to": "user@test.com"}),
            priority: Some("high".into()),
            scheduled_at: None,
            max_retries: Some(5),
            retry_delay_seconds: Some(30),
        };

        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("email"));
        assert!(json.contains("high"));
    }

    #[test]
    fn test_worker_creation() {
        let worker = Worker::new("test-worker".into(), vec!["email".into(), "general".into()]);

        assert_eq!(worker.name, "test-worker");
        assert_eq!(worker.tags.len(), 2);
        assert!(worker.tags.contains(&"email".into()));
        assert_eq!(worker.status, shared::models::worker::WorkerStatus::Online);
    }

    #[test]
    fn test_heartbeat_with_current_job() {
        let worker_id = Uuid::new_v4();
        let job_id = Uuid::new_v4();
        let heartbeat =
            Heartbeat::new(worker_id, "busy-worker".into(), "busy".into(), Some(job_id));

        assert_eq!(heartbeat.status, "busy");
        assert_eq!(heartbeat.current_job, Some(job_id));
        assert_eq!(heartbeat.worker_id, worker_id);
    }

    #[test]
    fn test_delayed_job_scheduling() {
        let future_time = chrono::Utc::now() + chrono::Duration::hours(1);
        let job = Job::new(
            "backup".into(),
            serde_json::json!({"db": "prod"}),
            Priority::Low,
            Some(future_time),
        );

        assert!(job.scheduled_at.is_some());
        assert!(job.scheduled_at.unwrap() > chrono::Utc::now());
    }
}
