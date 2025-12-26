//! # Handlers de la API
//!
//! Implementa los handlers para los endpoints de la API REST.

use axum::{
    extract::{Query, State},
    Json,
};
use std::sync::Arc;
use std::time::Instant;
use chrono::Utc;
use uuid::Uuid;

use super::error::ApiError;
use super::models::*;
use super::auth::{generate_token, verify_credentials, AuthUser};
use crate::database::DatabasePool;

/// Estado compartido de la aplicación
#[derive(Clone)]
pub struct AppState {
    pub db_pool: DatabasePool,
    pub start_time: Instant,
}

impl AppState {
    pub fn new(db_pool: DatabasePool) -> Self {
        Self {
            db_pool,
            start_time: Instant::now(),
        }
    }
}

/// Handler de búsqueda
/// 
/// GET /api/v1/search?query=...&page=1&page_size=10
#[utoipa::path(
    get,
    path = "/api/v1/search",
    params(
        ("query" = String, Query, description = "Consulta de búsqueda"),
        ("page" = Option<i64>, Query, description = "Página de resultados"),
        ("page_size" = Option<i64>, Query, description = "Tamaño de página"),
    ),
    responses(
        (status = 200, description = "Resultados de búsqueda", body = SearchApiResponse),
        (status = 400, description = "Parámetros inválidos"),
    ),
    tag = "search"
)]
pub async fn search_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchRequest>,
) -> Result<Json<SearchApiResponse>, ApiError> {
    let start = Instant::now();
    
    // Validar parámetros
    if params.query.trim().is_empty() {
        return Err(ApiError::bad_request("La consulta no puede estar vacía"));
    }

    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10).min(100);
    let offset = (page - 1) * page_size;

    // Buscar en la base de datos usando búsqueda full-text
    let search_query = format!("%{}%", params.query);
    
    let results_query = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>, Option<String>, Option<i32>, Option<chrono::DateTime<Utc>>, Option<f32>)>(
        r#"
        SELECT 
            id,
            url,
            title,
            content,
            domain,
            word_count,
            crawled_at,
            ts_rank(search_vector, plainto_tsquery('spanish', $1)) as rank
        FROM documents
        WHERE 
            search_vector @@ plainto_tsquery('spanish', $1)
            OR title ILIKE $2
            OR content ILIKE $2
        ORDER BY rank DESC NULLS LAST, crawled_at DESC
        LIMIT $3 OFFSET $4
        "#
    )
    .bind(&params.query)
    .bind(&search_query)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.db_pool)
    .await
    .map_err(|e| ApiError::internal(&format!("Error en búsqueda: {}", e)))?;

    // Contar total de resultados
    let total_count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) as count
        FROM documents
        WHERE 
            search_vector @@ plainto_tsquery('spanish', $1)
            OR title ILIKE $2
            OR content ILIKE $2
        "#
    )
    .bind(&params.query)
    .bind(&search_query)
    .fetch_one(&state.db_pool)
    .await
    .map_err(|e| ApiError::internal(&format!("Error contando resultados: {}", e)))?;

    let total_results = total_count.0;
    let total_pages = ((total_results as f64) / (page_size as f64)).ceil() as i64;

    // Convertir resultados a SearchResultItem
    let results: Vec<SearchResultItem> = results_query
        .into_iter()
        .map(|(id, url, title, content, domain, _word_count, crawled_at, rank)| {
            let snippet = content
                .as_ref()
                .map(|c: &String| {
                    let max_len = 200;
                    if c.len() > max_len {
                        format!("{}...", &c[..max_len])
                    } else {
                        c.clone()
                    }
                })
                .unwrap_or_default();

            SearchResultItem {
                id,
                url,
                title,
                snippet,
                domain,
                relevance_score: rank.unwrap_or(0.0),
                crawled_at: crawled_at.unwrap_or_else(|| Utc::now()),
            }
        })
        .collect();

    let query_time_ms = start.elapsed().as_millis() as u64;

    Ok(Json(SearchApiResponse {
        results,
        total_results,
        query_time_ms,
        page,
        page_size,
        total_pages,
        suggestions: None,
    }))
}

/// Handler de login
/// 
/// POST /api/v1/auth/login
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login exitoso", body = LoginResponse),
        (status = 401, description = "Credenciales inválidas"),
    ),
    tag = "auth"
)]
pub async fn login_handler(
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    // Verificar credenciales
    if !verify_credentials(&request.username, &request.password) {
        return Err(ApiError::unauthorized("Credenciales inválidas"));
    }

    // Generar token
    let token = generate_token(&request.username, "admin")?;

    Ok(Json(LoginResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in: 86400, // 24 horas
    }))
}

/// Handler de métricas
/// 
/// GET /api/v1/metrics
#[utoipa::path(
    get,
    path = "/api/v1/metrics",
    responses(
        (status = 200, description = "Métricas del sistema", body = MetricsResponse),
        (status = 401, description = "No autorizado"),
    ),
    security(("bearer_auth" = [])),
    tag = "admin"
)]
pub async fn metrics_handler(
    State(_state): State<Arc<AppState>>,
    _user: AuthUser,
) -> Result<Json<MetricsResponse>, ApiError> {
    // TODO: Obtener métricas reales de la base de datos
    let metrics = MetricsResponse {
        total_documents: 0,
        total_terms: 0,
        total_domains: 0,
        queries_last_hour: 0,
        avg_latency_ms: 0.0,
        memory_usage_bytes: 0,
        timestamp: Utc::now(),
    };

    Ok(Json(metrics))
}

/// Handler de salud del sistema
/// 
/// GET /api/v1/health
#[utoipa::path(
    get,
    path = "/api/v1/health",
    responses(
        (status = 200, description = "Estado del sistema", body = HealthResponse),
    ),
    tag = "system"
)]
pub async fn health_handler(
    State(state): State<Arc<AppState>>,
) -> Json<HealthResponse> {
    let uptime = state.start_time.elapsed().as_secs();
    
    // TODO: Verificar conexión real a la base de datos
    let db_status = "healthy";

    Json(HealthResponse {
        status: "healthy".to_string(),
        database: db_status.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: uptime,
    })
}

/// Handler para iniciar crawling (admin)
/// 
/// POST /api/v1/admin/crawl
#[utoipa::path(
    post,
    path = "/api/v1/admin/crawl",
    request_body = CrawlRequest,
    responses(
        (status = 200, description = "Crawling iniciado", body = CrawlStatusResponse),
        (status = 401, description = "No autorizado"),
    ),
    security(("bearer_auth" = [])),
    tag = "admin"
)]
pub async fn start_crawl_handler(
    State(_state): State<Arc<AppState>>,
    _user: AuthUser,
    Json(_request): Json<CrawlRequest>,
) -> Result<Json<CrawlStatusResponse>, ApiError> {
    // TODO: Implementar inicio de crawling real
    let job_id = Uuid::new_v4();

    Ok(Json(CrawlStatusResponse {
        job_id,
        status: "pending".to_string(),
        urls_processed: 0,
        urls_pending: 1,
        errors_count: 0,
        started_at: None,
    }))
}

/// Handler para obtener estado de crawling
/// 
/// GET /api/v1/admin/crawl/:job_id
#[utoipa::path(
    get,
    path = "/api/v1/admin/crawl/{job_id}",
    params(
        ("job_id" = Uuid, Path, description = "ID del trabajo de crawling"),
    ),
    responses(
        (status = 200, description = "Estado del crawling", body = CrawlStatusResponse),
        (status = 404, description = "Trabajo no encontrado"),
    ),
    security(("bearer_auth" = [])),
    tag = "admin"
)]
pub async fn crawl_status_handler(
    State(_state): State<Arc<AppState>>,
    _user: AuthUser,
    axum::extract::Path(job_id): axum::extract::Path<Uuid>,
) -> Result<Json<CrawlStatusResponse>, ApiError> {
    // TODO: Obtener estado real del trabajo
    Ok(Json(CrawlStatusResponse {
        job_id,
        status: "completed".to_string(),
        urls_processed: 100,
        urls_pending: 0,
        errors_count: 2,
        started_at: Some(Utc::now()),
    }))
}
