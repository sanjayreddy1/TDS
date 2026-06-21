CREATE TABLE IF NOT EXISTS job_logs (
    id              SERIAL PRIMARY KEY,
    job_id          UUID,
    worker_id       UUID,
    event_type      VARCHAR(50) NOT NULL,
    metadata        JSONB DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_job_logs_job_id ON job_logs(job_id);
CREATE INDEX idx_job_logs_worker_id ON job_logs(worker_id);
CREATE INDEX idx_job_logs_event_type ON job_logs(event_type);
CREATE INDEX idx_job_logs_created_at ON job_logs(created_at);
