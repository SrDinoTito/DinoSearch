//! # Modelos de Crawling
//!
//! Modelos relacionados con trabajos de crawling y autoridad de dominios.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Representa un trabajo de crawling
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CrawlJob {
    pub id: Uuid,
    pub url: String,
    pub priority: i32,
    pub status: String,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub retry_count: i32,
    pub max_retries: i32,
    pub error_message: Option<String>,
    pub worker_id: Option<String>,
}

impl CrawlJob {
    /// Crea un nuevo trabajo de crawling
    pub fn new(url: String, priority: i32) -> Self {
        Self {
            id: Uuid::new_v4(),
            url,
            priority,
            status: "pending".to_string(),
            scheduled_at: Utc::now(),
            started_at: None,
            completed_at: None,
            retry_count: 0,
            max_retries: 3,
            error_message: None,
            worker_id: None,
        }
    }
}

/// Representa la autoridad de un dominio
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DomainAuthority {
    pub id: Uuid,
    pub domain: String,
    pub pagerank_score: f32,
    pub trust_score: f32,
    pub spam_score: f32,
    pub total_pages: i32,
    pub total_inbound_links: i32,
    pub last_calculated: DateTime<Utc>,
}
