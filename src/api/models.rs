//! # Modelos de la API REST
//!
//! Define los modelos de request/response para la API.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// Request de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct SearchRequest {
    /// Consulta de búsqueda
    #[validate(length(min = 1, max = 500))]
    pub query: String,
    /// Página de resultados (default: 1)
    #[validate(range(min = 1))]
    pub page: Option<i64>,
    /// Tamaño de página (default: 10, max: 100)
    #[validate(range(min = 1, max = 100))]
    pub page_size: Option<i64>,
    /// Filtro por idioma
    pub language: Option<String>,
    /// Filtro por dominio
    pub domain: Option<String>,
}

/// Resultado individual de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SearchResultItem {
    /// ID del documento
    pub id: Uuid,
    /// URL del documento
    pub url: String,
    /// Título del documento
    pub title: Option<String>,
    /// Snippet con términos resaltados
    pub snippet: String,
    /// Puntuación de relevancia (0.0 - 1.0)
    pub relevance_score: f32,
    /// Dominio del documento
    pub domain: Option<String>,
    /// Fecha de crawling
    pub crawled_at: DateTime<Utc>,
}

/// Respuesta de búsqueda
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SearchApiResponse {
    /// Lista de resultados
    pub results: Vec<SearchResultItem>,
    /// Total de resultados encontrados
    pub total_results: i64,
    /// Tiempo de consulta en milisegundos
    pub query_time_ms: u64,
    /// Página actual
    pub page: i64,
    /// Tamaño de página
    pub page_size: i64,
    /// Total de páginas
    pub total_pages: i64,
    /// Sugerencias de búsqueda
    pub suggestions: Option<Vec<String>>,
}

/// Request para iniciar crawling
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct CrawlRequest {
    /// URL inicial para crawlear
    #[validate(url)]
    pub url: String,
    /// Profundidad máxima (default: 3)
    #[validate(range(min = 1, max = 10))]
    pub max_depth: Option<i32>,
    /// Máximo de URLs a procesar
    #[validate(range(min = 1, max = 10000))]
    pub max_urls: Option<i32>,
}

/// Respuesta de estado de crawling
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CrawlStatusResponse {
    /// ID del trabajo de crawling
    pub job_id: Uuid,
    /// Estado actual
    pub status: String,
    /// URLs procesadas
    pub urls_processed: i64,
    /// URLs pendientes
    pub urls_pending: i64,
    /// Errores encontrados
    pub errors_count: i64,
    /// Fecha de inicio
    pub started_at: Option<DateTime<Utc>>,
}

/// Métricas del sistema
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MetricsResponse {
    /// Total de documentos indexados
    pub total_documents: i64,
    /// Total de términos únicos
    pub total_terms: i64,
    /// Total de dominios
    pub total_domains: i64,
    /// Consultas en la última hora
    pub queries_last_hour: i64,
    /// Latencia promedio (ms)
    pub avg_latency_ms: f64,
    /// Uso de memoria (bytes)
    pub memory_usage_bytes: u64,
    /// Timestamp de las métricas
    pub timestamp: DateTime<Utc>,
}

/// Request de autenticación
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    /// Nombre de usuario
    #[validate(length(min = 3, max = 50))]
    pub username: String,
    /// Contraseña
    #[validate(length(min = 8))]
    pub password: String,
}

/// Respuesta de autenticación
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    /// Token JWT
    pub token: String,
    /// Tipo de token
    pub token_type: String,
    /// Tiempo de expiración en segundos
    pub expires_in: i64,
}

/// Respuesta de salud del sistema
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Estado general
    pub status: String,
    /// Estado de la base de datos
    pub database: String,
    /// Versión del sistema
    pub version: String,
    /// Uptime en segundos
    pub uptime_seconds: u64,
}
