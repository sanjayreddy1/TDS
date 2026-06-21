# Architecture

## Overview

The Distributed Task Scheduler follows a master-worker architecture:

- **Scheduler** - Central coordinator that accepts jobs, manages queues, and assigns work to workers
- **Workers** - Execute jobs and report results back to the scheduler
- **PostgreSQL** - Persistent storage for jobs, workers, and logs
- **Redis** - In-memory queue and caching layer

## Components

### Scheduler
```
┌─────────────────────────────────────┐
│            Scheduler                 │
│  ┌──────────┐  ┌──────────────────┐ │
│  │  REST API │  │  Dispatch Loop   │ │
│  │(Actix-Web)│  │  (Background)    │ │
│  └─────┬────┘  └────────┬─────────┘ │
│        │                 │           │
│  ┌─────▼─────────────────▼─────────┐ │
│  │       Scheduler Service         │ │
│  │  ┌──────────┐ ┌──────────────┐  │ │
│  │  │Job Queue │ │Worker Registry│  │ │
│  │  └──────────┘ └──────────────┘  │ │
│  └─────────────┬───────────────────┘ │
│                │                      │
│  ┌─────────────▼───────────────────┐ │
│  │    Database (PostgreSQL/Redis)  │ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
```

### Worker
```
┌─────────────────────────────────────┐
│            Worker                    │
│  ┌──────────────┐ ┌───────────────┐ │
│  │Scheduler     │ │Heartbeat      │ │
│  │Client        │ │Service        │ │
│  └──────┬───────┘ └──────┬────────┘ │
│         │                 │          │
│  ┌──────▼─────────────────▼────────┐ │
│  │        Job Executor             │ │
│  │  ┌──────────┐ ┌──────────────┐  │ │
│  │  │Email Job │ │  Image Job   │  │ │
│  │  ├──────────┤ ├──────────────┤  │ │
│  │  │Data Job  │ │  ...         │  │ │
│  │  └──────────┘ └──────────────┘  │ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
```

## Data Flow

1. Client submits a job via REST API
2. Scheduler assigns priority and enqueues the job
3. Dispatch loop picks up the job and assigns it to an available worker
4. Worker executes the job and sends the result back
5. Scheduler updates the job status and stores the result
6. If the job fails, retry mechanism reschedules it
7. After max retries, the job moves to the dead letter queue

## Scalability

- Workers are stateless and can be added/removed dynamically
- The scheduler uses in-memory queues for low latency
- PostgreSQL provides durable storage for job persistence
- Redis can be used as a distributed queue for multi-scheduler deployments
