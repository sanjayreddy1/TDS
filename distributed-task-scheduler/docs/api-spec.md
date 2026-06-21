# API Specification

Base URL: `http://localhost:8080/api/v1`

## Health

### GET /health

Returns the health status of the scheduler.

**Response:**
```json
{
  "status": "healthy",
  "workers_online": 2,
  "workers_total": 2,
  "version": "0.1.0"
}
```

### GET /ping

Simple ping endpoint.

**Response:**
```json
{
  "status": "pong"
}
```

## Jobs

### POST /jobs

Create a new job.

**Request Body:**
```json
{
  "job_type": "email",
  "payload": {
    "to": "user@example.com",
    "subject": "Welcome!",
    "body": "Hello and welcome!"
  },
  "priority": "high",
  "scheduled_at": null,
  "max_retries": 3,
  "retry_delay_seconds": 10
}
```

**Priority values:** `low`, `medium`, `high`, `critical`

**Response (201):**
```json
{
  "id": "uuid",
  "job_type": "email",
  "status": "queued",
  "priority": "high",
  "created_at": "2024-01-01T00:00:00Z"
}
```

### GET /jobs

List all jobs.

**Query Parameters:**
- `status` (optional): Filter by status
- `limit` (optional, default: 20): Page size
- `offset` (optional, default: 0): Page offset

**Response (200):**
```json
{
  "jobs": [...],
  "total": 1
}
```

### POST /jobs/claim

Claim a job for a worker (pull-based dispatch).

**Request Body:**
```json
{
  "worker_id": "uuid"
}
```

**Response (200):**
```json
{
  "job": {
    "id": "uuid",
    "job_type": "email",
    "payload": {...},
    "status": "running",
    "priority": "high",
    ...
  }
}
```

If no jobs available: `{"job": null}`

### GET /jobs/{id}

Get a specific job by ID.

**Response (200):**
```json
{
  "id": "uuid",
  "job_type": "email",
  "payload": {...},
  "status": "completed",
  "priority": "high",
  "max_retries": 3,
  "retry_count": 0,
  "result": {"status": "sent"},
  "created_at": "2024-01-01T00:00:00Z",
  "updated_at": "2024-01-01T00:00:05Z"
}
```

**Response (404):**
```json
{
  "error": "not_found",
  "message": "Job not found"
}
```

### POST /jobs/{id}/cancel

Cancel a pending or queued job.

**Response (200):**
```json
{
  "id": "uuid",
  "status": "cancelled"
}
```

### POST /jobs/{id}/result

Submit job execution result from a worker.

**Request Body:**
```json
{
  "status": "completed",
  "result": {"status": "sent"},
  "error": null
}
```

**Response (200):**
```json
{
  "status": "ok"
}
```

## Workers

### POST /workers

Register a new worker.

**Request Body:**
```json
{
  "name": "worker-1",
  "tags": ["email", "general"]
}
```

**Response (201):**
```json
{
  "id": "uuid",
  "name": "worker-1",
  "status": "online",
  "tags": ["email", "general"]
}
```

### GET /workers

List all registered workers.

**Response (200):**
```json
{
  "workers": [
    {
      "id": "uuid",
      "name": "worker-1",
      "status": "online",
      "current_job": null,
      "tags": ["email"],
      "last_heartbeat": "2024-01-01T00:00:00Z",
      "registered_at": "2024-01-01T00:00:00Z"
    }
  ],
  "total": 1
}
```

## Heartbeat

### POST /heartbeat

Worker sends a heartbeat to indicate it's alive.

**Request Body:**
```json
{
  "worker_id": "uuid",
  "worker_name": "worker-1",
  "status": "online",
  "current_job": null,
  "timestamp": "2024-01-01T00:00:00Z"
}
```

**Response (200):**
```json
{
  "status": "ok"
}
```

## Metrics

### GET /metrics

**Response (200):**
```json
{
  "workers_online": 2,
  "workers_total": 2,
  "jobs_pending": 5,
  "jobs_running": 1,
  "jobs_completed": 100,
  "jobs_failed": 3,
  "queue_size": 5,
  "version": "0.1.0"
}
```

## Dashboard

### GET /dashboard (Browser)

A real-time HTML dashboard showing system metrics and recent jobs. Auto-refreshes every 3 seconds.

## Dead Letter Queue

### GET /jobs/dead-letter

List all jobs in the dead letter queue (failed after max retries).

**Response (200):**
```json
{
  "jobs": [...],
  "total": 1
}
```

### POST /jobs/dead-letter/{id}/replay

Replay a dead letter job by resetting its retry count and re-enqueuing it.

**Response (200):**
```json
{
  "id": "uuid",
  "status": "queued"
}
```

**Response (400):**
```json
{
  "error": "bad_request",
  "message": "Only dead letter jobs can be replayed"
}
```

## Error Responses

All error responses follow this format:

```json
{
  "error": "error_type",
  "message": "Human-readable error message"
}
```

**HTTP Status Codes:**
- `200` - Success
- `201` - Created
- `400` - Bad Request
- `401` - Unauthorized
- `404` - Not Found
- `503` - Service Unavailable
- `500` - Internal Server Error
