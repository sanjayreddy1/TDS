# Setup Guide

## Prerequisites

- **Rust** (1.75+): `rustup install stable`
- **Flutter SDK** (3.16+): [Install Flutter](https://docs.flutter.dev/get-started/install)
- **PostgreSQL** (16+): Docker or local install
- **Redis** (7+): Docker or local install (optional, graceful fallback)
- **Android SDK**: For building APK

## Quick Start (Docker)

```bash
# Start database services
docker compose up -d postgres redis

# Run migrations
# (Automatically applied via docker-entrypoint-initdb.d)

# Build and start scheduler
cargo run -p scheduler

# Run Flutter app
cd ../task_scheduler_app
flutter run
```

## Manual Setup

### 1. Database Setup

```bash
# Windows (as Administrator)
net start postgresql-x64-16

# Create database
psql -U postgres -c "CREATE USER scheduler WITH PASSWORD 'scheduler';"
psql -U postgres -c "CREATE DATABASE scheduler OWNER scheduler;"

# Run migrations
for f in migrations/*.sql; do psql -U scheduler -d scheduler -f $f; done
```

### 2. Backend Setup

```bash
# Set environment variables (edit .env if needed)
export DATABASE_URL=postgres://scheduler:scheduler@localhost:5432/scheduler
export REDIS_URL=redis://localhost:6379

# Build and run
cargo run -p scheduler
```

The scheduler starts on `http://localhost:8080`.

### 3. Flutter Setup

```bash
cd ../task_scheduler_app
flutter pub get
flutter run        # Run on connected device
flutter run -d windows  # Run on Windows desktop
flutter build apk --release  # Build APK
```

## Architecture

```
rust/                          # Monorepo root
├── distributed-task-scheduler/ # Rust backend
│   ├── shared/                # Domain models, DTOs, enums
│   ├── scheduler/             # API server, services, repositories
│   ├── worker/                # Worker agents
│   ├── client-sdk/            # Rust client SDK
│   ├── migrations/            # SQL migrations
│   └── docker-compose.yml     # Infrastructure
└── task_scheduler_app/         # Flutter frontend
    └── lib/
        ├── core/              # Constants, theme, exceptions
        ├── domain/            # Domain models, enums, interfaces
        ├── data/              # DTOs, API client, repositories
        ├── application/       # Providers, services
        └── presentation/      # Screens, widgets, routes
```

### Domain-Driven Design Layers

| Layer | Description | Dependencies |
|-------|-------------|-------------|
| **Domain** | Enterprise business rules, entities, enums | None |
| **Data** | API communication, DTOs, repository impls | Domain |
| **Application** | State management, service orchestration | Domain, Data |
| **Presentation** | UI components, screens, routing | Application |

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/v1/health` | Health check |
| GET | `/api/v1/ping` | Ping |
| GET | `/api/v1/metrics` | System metrics |
| POST | `/api/v1/jobs` | Create job |
| GET | `/api/v1/jobs` | List jobs |
| GET | `/api/v1/jobs/{id}` | Get job details |
| POST | `/api/v1/jobs/{id}/cancel` | Cancel job |
| POST | `/api/v1/jobs/{id}/result` | Submit job result |
| POST | `/api/v1/jobs/claim` | Claim a job (worker) |
| GET | `/api/v1/jobs/dead-letter` | List dead letter jobs |
| POST | `/api/v1/jobs/dead-letter/{id}/replay` | Replay dead letter job |
| POST | `/api/v1/workers` | Register worker |
| GET | `/api/v1/workers` | List workers |
| POST | `/api/v1/heartbeat` | Worker heartbeat |
| GET | `/dashboard` | Web dashboard |
