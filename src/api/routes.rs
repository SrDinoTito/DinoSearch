//! # Rutas de la API
//!
//! Define todas las rutas y configuración del router de Axum.

use axum::{
    routing::{get, post},
    Router,
    middleware,
};
use std::sync::Arc;
use tower_http::compression::CompressionLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::handlers::*;
use super::middleware::{cors_layer, logging_middleware};
use super::models::*;

/// Documentación OpenAPI
#[derive(OpenApi)]
#[openapi(
    paths(
        search_handler,
        login_handler,
        metrics_handler,
        health_handler,
        start_crawl_handler,
        crawl_status_handler,
    ),
    components(
        schemas(
            SearchRequest,
            SearchResultItem,
            SearchApiResponse,
            LoginRequest,
            LoginResponse,
            MetricsResponse,
            HealthResponse,
            CrawlRequest,
            CrawlStatusResponse,
        )
    ),
    tags(
        (name = "search", description = "Endpoints de búsqueda"),
        (name = "auth", description = "Autenticación"),
        (name = "admin", description = "Administración"),
        (name = "system", description = "Estado del sistema"),
    ),
    info(
        title = "DinoSearch API",
        version = "1.0.0",
        description = "API REST para el motor de búsqueda DinoSearch",
        license(name = "MIT"),
    ),
    servers(
        (url = "http://localhost:3000", description = "Servidor local"),
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

/// Addon de seguridad para OpenAPI
struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer
                    )
                ),
            );
        }
    }
}

/// Crea el router principal de la API
pub fn create_router(state: Arc<AppState>) -> Router {
    // Rutas públicas
    let public_routes = Router::new()
        .route("/health", get(health_handler))
        .route("/search", get(search_handler))
        .route("/auth/login", post(login_handler));

    // Rutas de administración (requieren autenticación)
    let admin_routes = Router::new()
        .route("/metrics", get(metrics_handler))
        .route("/crawl", post(start_crawl_handler))
        .route("/crawl/:job_id", get(crawl_status_handler));

    // Combinar rutas bajo /api/v1
    let api_routes = Router::new()
        .merge(public_routes)
        .nest("/admin", admin_routes);

    // Router principal con middleware
    Router::new()
        .nest("/api/v1", api_routes)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(middleware::from_fn(logging_middleware))
        .layer(cors_layer())
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Crea el router para testing (sin middleware de logging)
#[cfg(test)]
pub fn create_test_router(state: Arc<AppState>) -> Router {
    let public_routes = Router::new()
        .route("/health", get(health_handler))
        .route("/search", get(search_handler))
        .route("/auth/login", post(login_handler));

    let admin_routes = Router::new()
        .route("/metrics", get(metrics_handler))
        .route("/crawl", post(start_crawl_handler));

    Router::new()
        .nest("/api/v1", public_routes)
        .nest("/api/v1/admin", admin_routes)
        .with_state(state)
}
