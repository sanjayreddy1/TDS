# Database Design

## Entity Relationship Diagram

```
┌─────────────────────────────────────────────────────────┐
│                        jobs                              │
├─────────────────────────────────────────────────────────┤
│ id              UUID           PRIMARY KEY              │
│ job_type        VARCHAR(100)   NOT NULL                 │
│ payload         JSONB          NOT NULL DEFAULT '{}'    │
│ status          VARCHAR(20)    NOT NULL DEFAULT 'pending'│
│ priority        VARCHAR(20)    NOT NULL DEFAULT 'medium' │
│ max_retries     INTEGER        NOT NULL DEFAULT 3        │
│ retry_count     INTEGER        NOT NULL DEFAULT 0        │
│ retry_delay_seconds BIGINT     NOT NULL DEFAULT 10       │
│ scheduled_at    TIMESTAMPTZ                              │
│ started_at      TIMESTAMPTZ                              │
│ completed_at    TIMESTAMPTZ                              │
│ assigned_worker UUID                                     │
│ result          JSONB                                    │
│ error_message   TEXT                                     │
│ created_at      TIMESTAMPTZ    NOT NULL DEFAULT NOW()    │
│ updated_at      TIMESTAMPTZ    NOT NULL DEFAULT NOW()    │
└─────────────────────────────────────────────────────────┘
                            │
                            │ assigned_worker
                            ▼
┌─────────────────────────────────────────────────────────┐
│                       workers                             │
├─────────────────────────────────────────────────────────┤
│ id              UUID           PRIMARY KEY              │
│ name            VARCHAR(255)   NOT NULL                 │
│ status          VARCHAR(20)    NOT NULL DEFAULT 'online' │
│ current_job     UUID                                     │
│ tags            TEXT[]         NOT NULL DEFAULT '{}'     │
│ last_heartbeat  TIMESTAMPTZ    NOT NULL DEFAULT NOW()    │
│ registered_at   TIMESTAMPTZ    NOT NULL DEFAULT NOW()    │
└─────────────────────────────────────────────────────────┘
                            │
                            │ job_id / worker_id
                            ▼
┌─────────────────────────────────────────────────────────┐
│                      job_logs                             │
├─────────────────────────────────────────────────────────┤
│ id              SERIAL         PRIMARY KEY              │
│ job_id          UUID                                     │
│ worker_id       UUID                                     │
│ event_type      VARCHAR(50)    NOT NULL                 │
│ metadata        JSONB          DEFAULT '{}'              │
│ created_at      TIMESTAMPTZ    NOT NULL DEFAULT NOW()    │
└─────────────────────────────────────────────────────────┘
```

## Indexes

### jobs
- `idx_jobs_status` - Filter by status
- `idx_jobs_priority` - Sort by priority
- `idx_jobs_created_at` - Order by creation time
- `idx_jobs_scheduled_at` - Find scheduled jobs
- `idx_jobs_assigned_worker` - Find jobs for a specific worker

### workers
- `idx_workers_status` - Find online/offline workers
- `idx_workers_last_heartbeat` - Find expired workers

### job_logs
- `idx_job_logs_job_id` - Find logs for a job
- `idx_job_logs_worker_id` - Find logs for a worker
- `idx_job_logs_event_type` - Filter by event type
- `idx_job_logs_created_at` - Order by time

## Job Statuses

| Status | Description |
|--------|-------------|
| pending | Initial state |
| queued | In the queue waiting for a worker |
| running | Being executed by a worker |
| completed | Successfully finished |
| failed | Execution failed |
| cancelled | Cancelled by user |
| retrying | Queued for retry |
| dead_letter | Exceeded max retries |

## Worker Statuses

| Status | Description |
|--------|-------------|
| online | Available for work |
| busy | Currently executing a job |
| offline | No heartbeat received |
