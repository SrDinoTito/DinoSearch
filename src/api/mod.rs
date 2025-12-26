//! # Módulo de API REST
//!
//! Este módulo implementa la API REST usando Axum para DinoSearch.
//!
//! ## Endpoints principales:
//! - `/api/v1/search` - Búsqueda de documentos
//! - `/api/v1/admin` - Administración del sistema
//! - `/api/v1/metrics` - Métricas de rendimiento
//!
//! ## Autenticación:
//! La API usa tokens JWT para autenticación.
//!
//! ## Documentación:
//! Swagger UI disponible en `/swagger-ui`

pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod auth;
pub mod error;

pub use routes::{create_router, ApiDoc};
pub use handlers::AppState;
pub use error::ApiError;
