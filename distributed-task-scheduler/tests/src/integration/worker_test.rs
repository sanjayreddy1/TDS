#[cfg(test)]
mod tests {
    use shared::models::heartbeat::Heartbeat;
    use uuid::Uuid;

    #[test]
    fn test_heartbeat_creation() {
        let worker_id = Uuid::new_v4();
        let heartbeat = Heartbeat::new(worker_id, "test-worker".into(), "online".into(), None);

        assert_eq!(heartbeat.worker_id, worker_id);
        assert_eq!(heartbeat.worker_name, "test-worker");
        assert_eq!(heartbeat.status, "online");
        assert!(heartbeat.current_job.is_none());
    }

    #[test]
    fn test_heartbeat_with_job() {
        let worker_id = Uuid::new_v4();
        let job_id = Uuid::new_v4();
        let heartbeat =
            Heartbeat::new(worker_id, "busy-worker".into(), "busy".into(), Some(job_id));

        assert_eq!(heartbeat.status, "busy");
        assert_eq!(heartbeat.current_job, Some(job_id));
    }
}
