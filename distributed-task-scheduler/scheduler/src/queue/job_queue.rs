use chrono::Utc;
use shared::models::job::Job;
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct JobQueue {
    inner: Arc<Mutex<InnerQueue>>,
}

struct InnerQueue {
    queue: VecDeque<Job>,
    delayed: Vec<Job>,
}

impl JobQueue {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(InnerQueue {
                queue: VecDeque::new(),
                delayed: Vec::new(),
            })),
        }
    }

    pub async fn enqueue(&self, job: Job) {
        let mut inner = self.inner.lock().await;
        inner.queue.push_back(job);
    }

    pub async fn dequeue(&self) -> Option<Job> {
        let mut inner = self.inner.lock().await;
        let now = Utc::now();

        let ready = inner
            .delayed
            .drain_filter(|j| j.scheduled_at.map_or(true, |s| s <= now));

        for job in ready {
            inner.queue.push_back(job);
        }

        inner.queue.pop_front()
    }

    pub async fn enqueue_delayed(&self, job: Job) {
        let mut inner = self.inner.lock().await;
        inner.delayed.push(job);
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
