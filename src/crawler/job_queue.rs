//! # Cola de Trabajos de Crawling
//!
//! Gestiona la cola de URLs pendientes de crawlear usando la base de datos

use crate::database::DatabasePool;
use crate::error::Result;
use tracing::{debug, info};
use uuid::Uuid;

/// Cola de trabajos de crawling
pub struct JobQueue {
    pool: DatabasePool,
}

impl JobQueue {
    /// Crea una nueva cola de trabajos
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }

    /// Agrega una URL a la cola de crawling
    pub async fn enqueue(&self, url: &str, priority: i32) -> Result<Uuid> {
        let job_id = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO crawl_jobs (url, priority, status)
            VALUES ($1, $2, 'pending')
            RETURNING id
            "#
        )
        .bind(url)
        .bind(priority)
        .fetch_one(&self.pool)
        .await?;

        debug!(url = %url, priority = priority, job_id = %job_id, "Job enqueued");
        Ok(job_id)
    }

    /// Obtiene el siguiente trabajo pendiente (mayor prioridad primero)
    pub async fn dequeue(&self, worker_id: usize) -> Result<Option<CrawlJob>> {
        let result = sqlx::query_as::<_, CrawlJob>(
            r#"
            UPDATE crawl_jobs
            SET status = 'processing',
                started_at = NOW(),
                worker_id = $1
            WHERE id = (
                SELECT id FROM crawl_jobs
                WHERE status = 'pending'
                ORDER BY priority ASC, scheduled_at ASC
                LIMIT 1
                FOR UPDATE SKIP LOCKED
            )
            RETURNING id, url, priority, retry_count, max_retries
            "#
        )
        .bind(worker_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        if let Some(ref job) = result {
            debug!(
                job_id = %job.id,
                url = %job.url,
                worker_id = worker_id,
                "Job dequeued"
            );
        }

        Ok(result)
    }

    /// Marca un trabajo como completado
    pub async fn mark_completed(&self, job_id: Uuid) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE crawl_jobs
            SET status = 'completed',
                completed_at = NOW()
            WHERE id = $1
            "#
        )
        .bind(job_id)
        .execute(&self.pool)
        .await?;

        debug!(job_id = %job_id, "Job marked as completed");
        Ok(())
    }

    /// Marca un trabajo como fallido y programa reintento si es posible
    pub async fn mark_failed(&self, job_id: Uuid, error_msg: &str) -> Result<()> {
        let updated = sqlx::query_scalar::<_, bool>(
            r#"
            UPDATE crawl_jobs
            SET 
                status = CASE 
                    WHEN retry_count < max_retries THEN 'pending'
                    ELSE 'failed'
                END,
                retry_count = retry_count + 1,
                error_message = $2,
                scheduled_at = CASE
                    WHEN retry_count < max_retries 
                    THEN NOW() + (INTERVAL '1 second' * POWER(2, retry_count))
                    ELSE scheduled_at
                END
            WHERE id = $1
            RETURNING (retry_count < max_retries)
            "#
        )
        .bind(job_id)
        .bind(error_msg)
        .fetch_one(&self.pool)
        .await?;

        if updated {
            info!(job_id = %job_id, "Job failed, scheduled for retry");
        } else {
            info!(job_id = %job_id, "Job failed permanently");
        }

        Ok(())
    }

    /// Obtiene el número de trabajos pendientes
    pub async fn pending_count(&self) -> Result<i64> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM crawl_jobs WHERE status = 'pending'"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count)
    }
}

/// Representa un trabajo de crawling
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CrawlJob {
    pub id: Uuid,
    pub url: String,
    pub priority: i32,
    pub retry_count: i32,
    pub max_retries: i32,
}
