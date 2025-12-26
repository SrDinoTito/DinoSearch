//! # Modelos de Búsqueda
//!
//! Modelos relacionados con búsqueda, índices y términos.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use super::document::Document;

/// Representa un término de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SearchTerm {
    pub id: Uuid,
    pub term: String,
    pub document_frequency: i32,
    pub total_frequency: i64,
    pub idf_score: Option<f32>,
    pub created_at: DateTime<Utc>,
}

/// Representa una entrada del índice invertido
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct InvertedIndex {
    pub id: Uuid,
    pub term_id: Uuid,
    pub document_id: Uuid,
    pub term_frequency: i32,
    pub positions: Vec<i32>,
    pub tf_idf_score: Option<f32>,
    pub bm25_score: Option<f32>,
}

/// Representa una entidad nombrada extraída
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct NamedEntity {
    pub id: Uuid,
    pub document_id: Uuid,
    pub entity_text: String,
    pub entity_type: String,
    pub confidence_score: f32,
    pub start_position: Option<i32>,
    pub end_position: Option<i32>,
}

/// Consulta de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub filters: Option<SearchFilters>,
    pub pagination: Option<Pagination>,
}

/// Filtros de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchFilters {
    pub language: Option<String>,
    pub domain: Option<String>,
    pub content_type: Option<String>,
}

/// Paginación de resultados
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub page_size: i64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 10,
        }
    }
}

/// Resultado de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub document: Document,
    pub relevance_score: f32,
    pub snippet: String,
    pub highlighted_terms: Vec<String>,
}

/// Respuesta de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
    pub total_results: i64,
    pub query_time_ms: u64,
    pub suggestions: Option<Vec<String>>,
    pub pagination: Pagination,
}
