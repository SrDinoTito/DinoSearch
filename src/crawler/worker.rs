//! # Worker de Crawling
//!
//! Worker concurrente que procesa trabajos de crawling

use crate::crawler::{JobQueue, RateLimiter, RobotsValidator};
use crate::database::DatabasePool;
use crate::error::Result;
use crate::request::fetch_url;
use crate::parser::linker::Linker;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};
use tracing::{info, warn, error, debug};

/// Worker de crawling concurrente
pub struct CrawlWorker {
    worker_id: usize,
    pool: DatabasePool,
    job_queue: Arc<JobQueue>,
    rate_limiter: Arc<RateLimiter>,
    robots_validator: Arc<RobotsValidator>,
    semaphore: Arc<Semaphore>,
}

impl CrawlWorker {
    /// Crea un nuevo worker
    pub fn new(
        worker_id: usize,
        pool: DatabasePool,
        job_queue: Arc<JobQueue>,
        rate_limiter: Arc<RateLimiter>,
        robots_validator: Arc<RobotsValidator>,
        semaphore: Arc<Semaphore>,
    ) -> Self {
        Self {
            worker_id,
            pool,
            job_queue,
            rate_limiter,
            robots_validator,
            semaphore,
        }
    }

    /// Ejecuta el worker en un loop continuo
    pub async fn run(&self) -> Result<()> {
        info!(worker_id = self.worker_id, "Worker iniciado");

        loop {
            // Verificar si hay trabajos pendientes
            let pending = self.job_queue.pending_count().await?;
            if pending == 0 {
                debug!(worker_id = self.worker_id, "No hay trabajos pendientes");
                sleep(Duration::from_secs(5)).await;
                continue;
            }

            // Adquirir permiso del semáforo
            let _permit = self.semaphore.acquire().await.unwrap();

            // Obtener siguiente trabajo
            let job = match self.job_queue.dequeue(self.worker_id).await? {
                Some(j) => j,
                None => {
                    sleep(Duration::from_millis(100)).await;
                    continue;
                }
            };

            info!(
                worker_id = self.worker_id,
                job_id = %job.id,
                url = %job.url,
                "Procesando trabajo"
            );

            // Procesar el trabajo
            match self.process_job(&job).await {
                Ok(_) => {
                    self.job_queue.mark_completed(job.id).await?;
                    info!(
                        worker_id = self.worker_id,
                        job_id = %job.id,
                        "Trabajo completado"
                    );
                }
                Err(e) => {
                    error!(
                        worker_id = self.worker_id,
                        job_id = %job.id,
                        error = %e,
                        "Error procesando trabajo"
                    );
                    self.job_queue.mark_failed(job.id, &e.to_string()).await?;
                }
            }
        }
    }

    /// Procesa un trabajo de crawling
    async fn process_job(&self, job: &crate::crawler::job_queue::CrawlJob) -> Result<()> {
        // Verificar robots.txt
        if !self.robots_validator.is_allowed(&job.url).await {
            warn!(url = %job.url, "URL bloqueada por robots.txt");
            return Ok(()); // No es un error, simplemente no crawleamos
        }

        // Aplicar rate limiting
        self.rate_limiter.wait_for_domain(&job.url).await;

        // Obtener crawl delay específico del dominio si existe
        if let Some(delay) = self.robots_validator.get_crawl_delay(&job.url).await {
            sleep(Duration::from_secs(delay)).await;
        }

        // Fetch contenido
        let content = fetch_url(&job.url).await?;
        
        debug!(
            url = %job.url,
            content_length = content.len(),
            "Contenido obtenido"
        );

        // Extraer enlaces
        let mut linker = Linker::new(100);
        linker.extract_links(&content)?;
        let links = linker.get_links();

        debug!(
            url = %job.url,
            links_count = links.len(),
            "Enlaces extraídos"
        );

        // Encolar nuevos enlaces encontrados
        for link in links {
            if let Ok(full_url) = self.normalize_url(&job.url, link) {
                // Encolar con prioridad más baja
                let _ = self.job_queue.enqueue(&full_url, job.priority + 1).await;
            }
        }

        Ok(())
    }

    /// Normaliza una URL relativa a absoluta
    fn normalize_url(&self, base: &str, link: &str) -> Result<String> {
        let base_url = url::Url::parse(base)?;
        let joined = base_url.join(link)?;
        Ok(joined.to_string())
    }
}
