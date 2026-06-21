#[cfg(test)]
mod tests {
    use shared::enums::priority::Priority;
    use shared::models::job::Job;
    use std::time::Instant;

    #[test]
    fn test_bulk_job_creation() {
        let start = Instant::now();
        let count = 10_000;

        let jobs: Vec<Job> = (0..count)
            .map(|i| {
                Job::new(
                    "email".into(),
                    serde_json::json!({"id": i, "data": "x".repeat(100)}),
                    Priority::Medium,
                    None,
                )
            })
            .collect();

        let duration = start.elapsed();
        println!("Created {} jobs in {:?}", count, duration);
        assert_eq!(jobs.len(), count);
    }

    #[test]
    fn test_priority_sorting_stress() {
        use shared::enums::priority::Priority;
        use std::collections::BinaryHeap;

        #[derive(Eq, PartialEq)]
        struct PJob {
            id: u64,
            priority: Priority,
        }

        impl Ord for PJob {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.priority.cmp(&other.priority)
            }
        }

        impl PartialOrd for PJob {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut heap = BinaryHeap::new();
        let count = 10_000;

        for i in 0..count {
            let priority = match i % 4 {
                0 => Priority::Critical,
                1 => Priority::High,
                2 => Priority::Medium,
                _ => Priority::Low,
            };
            heap.push(PJob { id: i, priority });
        }

        let mut last_priority = Priority::Critical;
        while let Some(job) = heap.pop() {
            assert!(job.priority <= last_priority);
            last_priority = job.priority;
        }
    }
}
