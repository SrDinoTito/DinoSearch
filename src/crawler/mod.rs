//! # Módulo de Crawling Distribuido
//!
//! Sistema de crawling escalable con soporte para:
//! - Distribución de trabajo entre workers
//! - Respeto a robots.txt
//! - Rate limiting por dominio
//! - Reintentos con backoff exponencial
//!
//! ## Componentes principales:
//! - `worker`: Workers concurrentes para crawling
//! - `robots`: Parser y validador de robots.txt
//! - `rate_limiter`: Control de velocidad por dominio
//! - `job_queue`: Cola de trabajos de crawling

pub mod worker;
pub mod robots;
pub mod rate_limiter;
pub mod job_queue;

pub use worker::CrawlWorker;
pub use robots::RobotsValidator;
pub use rate_limiter::RateLimiter;
pub use job_queue::JobQueue;

use crate::database::DatabasePool;
use crate::error::Result;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tracing::info;

/// Sistema de crawling distribuido
pub struct CrawlerSystem {
    pool: DatabasePool,
    max_workers: usize,
    rate_limiter: Arc<RateLimiter>,
    robots_validator: Arc<RobotsValidator>,
}

impl CrawlerSystem {
    /// Crea un nuevo sistema de crawling
    pub fn new(pool: DatabasePool, max_workers: usize) -> Self {
        Self {
            pool,
            max_workers,
            rate_limiter: Arc::new(RateLimiter::new()),
            robots_validator: Arc::new(RobotsValidator::new()),
        }
    }

    /// Inicia el sistema de crawling con múltiples workers
    pub async fn start(&self) -> Result<()> {
        info!(
            max_workers = self.max_workers,
            "Iniciando sistema de crawling distribuido"
        );

        let semaphore = Arc::new(Semaphore::new(self.max_workers));
        let job_queue = Arc::new(JobQueue::new(self.pool.clone()));

        // Crear workers
        let mut handles = vec![];
        for worker_id in 0..self.max_workers {
            let worker = CrawlWorker::new(
                worker_id,
                self.pool.clone(),
                job_queue.clone(),
                self.rate_limiter.clone(),
                self.robots_validator.clone(),
                semaphore.clone(),
            );

            let handle = tokio::spawn(async move {
                worker.run().await
            });

            handles.push(handle);
        }

        // Esperar a que todos los workers terminen
        for handle in handles {
            handle.await??;
        }

        info!("Sistema de crawling finalizado");
        Ok(())
    }
}
