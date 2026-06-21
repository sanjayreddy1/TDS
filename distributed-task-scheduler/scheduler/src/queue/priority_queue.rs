use chrono::Utc;
use shared::models::job::Job;
use std::collections::BinaryHeap;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct PriorityJobQueue {
    inner: Arc<Mutex<InnerPriorityQueue>>,
}

struct PriorityJob {
    job: Job,
}

impl Eq for PriorityJob {}

impl PartialEq for PriorityJob {
    fn eq(&self, other: &Self) -> bool {
        self.job.id == other.job.id
    }
}

impl Ord for PriorityJob {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .job
            .priority
            .cmp(&self.job.priority)
            .then_with(|| other.job.created_at.cmp(&self.job.created_at))
    }
}

impl PartialOrd for PriorityJob {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

struct InnerPriorityQueue {
    queue: BinaryHeap<PriorityJob>,
    delayed: Vec<PriorityJob>,
}

impl PriorityJobQueue {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(InnerPriorityQueue {
                queue: BinaryHeap::new(),
                delayed: Vec::new(),
            })),
        }
    }

    pub async fn enqueue(&self, job: Job) {
        let mut inner = self.inner.lock().await;
        inner.queue.push(PriorityJob { job });
    }

    pub async fn dequeue(&self) -> Option<Job> {
        let mut inner = self.inner.lock().await;
        let now = Utc::now();

        let ready = inner
            .delayed
            .drain_filter(|pj| pj.job.scheduled_at.map_or(true, |s| s <= now));

        for pj in ready {
            inner.queue.push(pj);
        }

        inner.queue.pop().map(|pj| pj.job)
    }

    pub async fn enqueue_delayed(&self, job: Job) {
        let mut inner = self.inner.lock().await;
        inner.delayed.push(PriorityJob { job });
    }

    pub async fn len(&self) -> usize {
        let inner = self.inner.lock().await;
        inner.queue.len() + inner.delayed.len()
    }

    pub async fn is_empty(&self) -> bool {
        self.len().await == 0
    }
}

trait DrainFilter<T> {
    fn drain_filter<F>(&mut self, f: F) -> Vec<T>
    where
        F: FnMut(&T) -> bool;
}

impl<T> DrainFilter<T> for Vec<T> {
    fn drain_filter<F>(&mut self, mut f: F) -> Vec<T>
    where
        F: FnMut(&T) -> bool,
    {
        let mut i = 0;
        let mut result = Vec::new();
        while i < self.len() {
            if f(&self[i]) {
                result.push(self.remove(i));
            } else {
                i += 1;
            }
        }
        result
    }
}
