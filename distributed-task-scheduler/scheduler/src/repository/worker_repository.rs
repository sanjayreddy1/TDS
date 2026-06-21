use shared::models::heartbeat::Heartbeat;
use shared::models::worker::Worker;
use sqlx::PgPool;
use uuid::Uuid;

pub struct WorkerRepository {
    pool: PgPool,
}

impl WorkerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, worker: &Worker) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO workers (id, name, status, tags, last_heartbeat, registered_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(worker.id)
        .bind(&worker.name)
        .bind(worker.status.as_str())
        .bind(&worker.tags)
        .bind(worker.last_heartbeat)
        .bind(worker.registered_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Worker>, sqlx::Error> {
        let row = sqlx::query_as::<_, WorkerRow>("SELECT * FROM workers WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.into()))
    }

    pub async fn update_status(&self, id: Uuid, status: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE workers SET status = $1 WHERE id = $2")
            .bind(status)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn update_heartbeat(&self, hb: &Heartbeat) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE workers SET status = $1, last_heartbeat = $2, current_job = $3 WHERE id = $4",
        )
        .bind(&hb.status)
        .bind(hb.timestamp)
        .bind(hb.current_job)
        .bind(hb.worker_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn record_heartbeat_log(&self, hb: &Heartbeat) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO job_logs (worker_id, event_type, metadata, created_at)
            VALUES ($1, 'heartbeat', $2, $3)
            "#,
        )
        .bind(hb.worker_id)
        .bind(serde_json::json!({"status": &hb.status, "current_job": hb.current_job}))
        .bind(hb.timestamp)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_all(&self) -> Result<Vec<Worker>, sqlx::Error> {
        let rows = sqlx::query_as::<_, WorkerRow>(
            "SELECT * FROM workers ORDER BY registered_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    pub async fn list_online(&self) -> Result<Vec<Worker>, sqlx::Error> {
        let rows = sqlx::query_as::<_, WorkerRow>(
            "SELECT * FROM workers WHERE status = 'online' ORDER BY registered_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    pub async fn remove_dead_workers(&self, timeout_seconds: u64) -> Result<Vec<Uuid>, sqlx::Error> {
        sqlx::query(
            "UPDATE workers SET status = 'offline' WHERE status != 'offline' AND EXTRACT(EPOCH FROM (NOW() - last_heartbeat)) > $1",
        )
        .bind(timeout_seconds as i64)
        .execute(&self.pool)
        .await?;

        let rows: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM workers WHERE status = 'offline'",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }
}

#[derive(sqlx::FromRow)]
struct WorkerRow {
    id: Uuid,
    name: String,
    status: String,
    current_job: Option<Uuid>,
    tags: Vec<String>,
    last_heartbeat: chrono::DateTime<chrono::Utc>,
    registered_at: chrono::DateTime<chrono::Utc>,
}

impl From<WorkerRow> for Worker {
    fn from(r: WorkerRow) -> Self {
        Worker {
            id: r.id,
            name: r.name,
            status: shared::models::worker::WorkerStatus::from_str(&r.status)
                .unwrap_or(shared::models::worker::WorkerStatus::Offline),
            current_job: r.current_job,
            tags: r.tags,
            last_heartbeat: r.last_heartbeat,
            registered_at: r.registered_at,
        }
    }
}
