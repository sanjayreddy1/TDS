# Distributed Task Scheduler

A distributed task scheduler built in Rust for managing and executing background jobs across multiple worker nodes.

## Architecture

```
                    ┌─────────────┐
                    │   Client    │
                    │    SDK      │
                    └──────┬──────┘
                           │ REST API
                           ▼
                    ┌─────────────┐
                    │  Scheduler  │
                    │  (Actix-Web)│
                    └──┬──┬──┬───┘
                       │  │  │
              ┌────────┘  │  └────────┐
              ▼           ▼           ▼
        ┌─────────┐ ┌─────────┐ ┌─────────┐
        │ Worker1 │ │ Worker2 │ │ Worker3 │
        └─────────┘ └─────────┘ └─────────┘
```

## Features

- **Job Submission** - Create, view, cancel, and list jobs via REST API
- **Priority Queue** - Critical, High, Medium, Low priority levels
- **Delayed Scheduling** - Schedule jobs for future execution
- **Worker Management** - Register, track, and monitor workers
- **Heartbeat Monitoring** - Detect and remove dead workers
- **Job Claiming** - Workers claim jobs via pull-based model
- **Result Submission** - Workers submit results back to scheduler
- **Retry Mechanism** - Automatic retry with configurable limits and delays
- **Dead Letter Queue** - Failed jobs after max retries
- **Database Persistence** - PostgreSQL for durable storage
- **Redis Support** - Optional Redis for distributed queueing
- **REST API** - Full REST API for external integration
- **Client SDK** - Rust SDK for easy integration
- **Metrics & Monitoring** - System metrics endpoint
- **Web Dashboard** - Real-time browser dashboard
- **Logging** - Comprehensive audit, error, and system logging
- **JWT Authentication** - Optional auth middleware
- **Scalability** - Horizontally scalable workers

## Quick Start

### Prerequisites

- Rust 2021+
- Docker & Docker Compose
- PostgreSQL 16
- Redis 7

### Run with Docker Compose

```bash
docker-compose up -d
```

This starts PostgreSQL, Redis, the scheduler, and two worker nodes.

### Run locally

1. Start dependencies:

```bash
docker-compose up -d postgres redis
```

2. Run migrations:

```bash
psql -h localhost -U scheduler -d scheduler -f migrations/001_create_jobs.sql
psql -h localhost -U scheduler -d scheduler -f migrations/002_create_workers.sql
psql -h localhost -U scheduler -d scheduler -f migrations/003_create_job_logs.sql
```

3. Start the scheduler:

```bash
cargo run --bin scheduler
```

4. Start worker(s):

```bash
cargo run --bin worker
```

5. Open the dashboard at http://localhost:8080/dashboard

### Using the Client SDK

```rust
use client_sdk::SchedulerClient;

let client = SchedulerClient::new("http://localhost:8080");

// Create a job
let job = client.create_job(
    "email",
    serde_json::json!({"to": "user@example.com", "subject": "Hello"}),
    Some("high"),
    None,
).await.unwrap();

// List jobs
let jobs = client.list_jobs().await.unwrap();

// Check health
let health = client.health_check().await.unwrap();

// Get metrics
let metrics = client.get_metrics().await.unwrap();
```

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | /api/v1/health | Health check |
| GET | /api/v1/ping | Ping |
| POST | /api/v1/jobs | Create a job |
| GET | /api/v1/jobs | List all jobs |
| POST | /api/v1/jobs/claim | Claim a job for a worker |
| GET | /api/v1/jobs/{id} | Get job details |
| POST | /api/v1/jobs/{id}/cancel | Cancel a job |
| POST | /api/v1/jobs/{id}/result | Submit job result |
| POST | /api/v1/workers | Register a worker |
| GET | /api/v1/workers | List all workers |
| POST | /api/v1/heartbeat | Worker heartbeat |
| GET | /api/v1/jobs/dead-letter | List dead letter jobs |
| POST | /api/v1/jobs/dead-letter/{id}/replay | Replay a dead letter job |
| GET | /api/v1/metrics | System metrics |
| GET | /dashboard | Web dashboard |

## Project Structure

```
├── scheduler/          # Scheduler server (Actix-Web)
│   ├── src/
│   │   ├── api/           # Route handlers
│   │   ├── config/        # Settings
│   │   ├── controllers/   # Request handlers
│   │   ├── database/      # DB connections
│   │   ├── errors/        # Error types
│   │   ├── middleware/     # Auth & logging
│   │   ├── models/        # Re-exports
│   │   ├── queue/         # FIFO & Priority queues
│   │   ├── repository/    # DB access layer
│   │   ├── services/      # Business logic
│   │   ├── utils/         # Helpers
│   │   └── worker_manager/# Registry & heartbeat
│   └── Dockerfile
├── worker/             # Worker node
│   ├── src/
│   │   ├── config/        # Worker settings
│   │   ├── errors/        # Error types
│   │   ├── jobs/          # Job handlers
│   │   ├── networking/    # HTTP & TCP clients
│   │   └── services/      # Heartbeat, executor
│   └── Dockerfile
├── client-sdk/         # Rust client SDK
├── shared/             # Shared types and models
├── migrations/         # Database migrations
├── docs/               # Documentation
└── tests/              # Integration & load tests
```

## Configuration

### Scheduler (.env)

| Variable | Default | Description |
|----------|---------|-------------|
| SCHEDULER_HOST | 0.0.0.0 | Bind address |
| SCHEDULER_PORT | 8080 | HTTP port |
| DATABASE_URL | (required) | PostgreSQL connection |
| REDIS_URL | redis://localhost:6379 | Redis connection |
| JWT_SECRET | change-me-in-production | JWT signing secret |
| WORKER_TIMEOUT_SECONDS | 15 | Worker timeout |
| HEARTBEAT_INTERVAL_SECONDS | 5 | Heartbeat check interval |
| MAX_RETRIES | 3 | Default max retries |
| RETRY_DELAY_SECONDS | 10 | Delay between retries |
| LOG_LEVEL | info | Log level |

### Worker (.env)

| Variable | Default | Description |
|----------|---------|-------------|
| SCHEDULER_URL | http://localhost:8080 | Scheduler URL |
| WORKER_NAME | auto-generated | Worker name |
| WORKER_TAGS | general | Comma-separated tags |
| HEARTBEAT_INTERVAL_SECONDS | 5 | Heartbeat frequency |
| LOG_LEVEL | info | Log level |

## Load Testing

Run the built-in stress tests:

```bash
cargo test --package tests -- --nocapture
```

This tests bulk job creation (10,000 jobs) and priority queue sorting.
