use chrono::Utc;
use shared::enums::job_status::JobStatus;
use shared::models::job::Job;
use sqlx::PgPool;
use uuid::Uuid;

pub struct JobRepository {
    pool: PgPool,
}

impl JobRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, job: &Job) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO jobs (id, job_type, payload, status, priority, max_retries, retry_count,
                              retry_delay_seconds, scheduled_at, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
        )
        .bind(job.id)
        .bind(&job.job_type)
        .bind(&job.payload)
        .bind(job.status.as_str())
        .bind(job.priority.as_str())
        .bind(job.max_retries as i32)
        .bind(job.retry_count as i32)
        .bind(job.retry_delay_seconds as i64)
        .bind(job.scheduled_at)
        .bind(job.created_at)
        .bind(job.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>, sqlx::Error> {
        let row = sqlx::query_as::<_, JobRow>("SELECT * FROM jobs WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.into()))
    }

    pub async fn update_status(
        &self,
        id: Uuid,
        status: &JobStatus,
        error_message: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE jobs SET status = $1, error_message = $2, updated_at = $3 WHERE id = $4",
        )
        .bind(status.as_str())
        .bind(error_message)
        .bind(Utc::now())
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_result(
        &self,
        id: Uuid,
        status: &JobStatus,
        result: Option<&serde_json::Value>,
        error_message: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        let now = Utc::now();
        let status_str = status.as_str();
        let completed_at = if status == &JobStatus::Completed { Some(now) } else { None };
        sqlx::query(
            r#"
            UPDATE jobs SET status = $1, result = $2, error_message = $3,
                completed_at = $4, updated_at = $5
            WHERE id = $6
            "#,
        )
        .bind(status_str)
        .bind(result)
        .bind(error_message)
        .bind(completed_at)
        .bind(now)
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Job>, sqlx::Error> {
        let rows = sqlx::query_as::<_, JobRow>(
            "SELECT * FROM jobs ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    pub async fn count_by_status(&self, status: &str) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM jobs WHERE status = $1")
            .bind(status)
            .fetch_one(&self.pool)
            .await?;
        Ok(row.0)
    }

    pub async fn find_by_status(&self, status: &JobStatus) -> Result<Vec<Job>, sqlx::Error> {
        let rows = sqlx::query_as::<_, JobRow>(
            "SELECT * FROM jobs WHERE status = $1 ORDER BY updated_at ASC LIMIT 100",
        )
        .bind(status.as_str())
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    pub async fn count(&self) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM jobs")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.0)
    }
}

#[derive(sqlx::FromRow)]
struct JobRow {
    id: Uuid,
    job_type: String,
    payload: serde_json::Value,
    status: String,
    priority: String,
    max_retries: i32,
    retry_count: i32,
    retry_delay_seconds: i64,
    scheduled_at: Option<chrono::DateTime<Utc>>,
    started_at: Option<chrono::DateTime<Utc>>,
    completed_at: Option<chrono::DateTime<Utc>>,
    assigned_worker: Option<Uuid>,
    result: Option<serde_json::Value>,
    error_message: Option<String>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

impl From<JobRow> for Job {
    fn from(r: JobRow) -> Self {
        Job {
            id: r.id,
            job_type: r.job_type,
            payload: r.payload,
            status: JobStatus::from_str(&r.status).unwrap_or(JobStatus::Pending),
            priority: shared::enums::priority::Priority::from_str(&r.priority)
                .unwrap_or(shared::enums::priority::Priority::Medium),
            max_retries: r.max_retries as u32,
            retry_count: r.retry_count as u32,
            retry_delay_seconds: r.retry_delay_seconds as u64,
            scheduled_at: r.scheduled_at,
            started_at: r.started_at,
            completed_at: r.completed_at,
            assigned_worker: r.assigned_worker,
            result: r.result,
            error_message: r.error_message,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
