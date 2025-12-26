//! # Repositorio de Trabajos de Crawling
//!
//! Maneja operaciones para trabajos de crawling.

use sqlx::{PgPool, query, query_as};
use uuid::Uuid;
use crate::error::Result;
use crate::database::models::CrawlJob;

/// Repositorio para trabajos de crawling
pub struct CrawlJobRepository {
    pool: PgPool,
}

impl CrawlJobRepository {
    /// Crea una nueva instancia del repositorio
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Inserta un nuevo trabajo de crawling
    pub async fn insert(&self, job: &CrawlJob) -> Result<Uuid> {
        let row = query(
            r#"
            INSERT INTO crawl_jobs (
                id, url, priority, status, scheduled_at,
                retry_count, max_retries
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#
        )
        .bind(&job.id)
        .bind(&job.url)
        .bind(&job.priority)
        .bind(&job.status)
        .bind(&job.scheduled_at)
        .bind(&job.retry_count)
        .bind(&job.max_retries)
        .fetch_one(&self.pool)
        .await?;

        use sqlx::Row;
        Ok(row.try_get(0)?)
    }

    /// Obtiene el siguiente trabajo pendiente
    pub async fn get_next_pending(&self) -> Result<Option<CrawlJob>> {
        let job = query_as::<_, CrawlJob>(
            r#"
            SELECT 
                id, url, priority, status, scheduled_at,
                started_at, completed_at, retry_count, max_retries,
                error_message, worker_id
            FROM crawl_jobs
            WHERE status = 'pending'
            ORDER BY priority ASC, scheduled_at ASC
            LIMIT 1
            FOR UPDATE SKIP LOCKED
            "#
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(job)
    }

    /// Actualiza el estado de un trabajo
    pub async fn update_status(&self, id: Uuid, status: &str) -> Result<()> {
        query("UPDATE crawl_jobs SET status = $2 WHERE id = $1")
            .bind(id)
            .bind(status)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Marca un trabajo como completado
    pub async fn mark_completed(&self, id: Uuid) -> Result<()> {
        query(
            r#"
            UPDATE crawl_jobs
            SET status = 'completed', completed_at = NOW()
            WHERE id = $1
            "#
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Marca un trabajo como fallido e incrementa el contador de reintentos
    pub async fn mark_failed(&self, id: Uuid, error_message: &str) -> Result<()> {
        query(
            r#"
            UPDATE crawl_jobs
            SET 
                status = CASE 
                    WHEN retry_count + 1 >= max_retries THEN 'failed'
                    ELSE 'pending'
                END,
                retry_count = retry_count + 1,
                error_message = $2
            WHERE id = $1
            "#
        )
        .bind(id)
        .bind(error_message)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
