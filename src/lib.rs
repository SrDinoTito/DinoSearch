//! # DinoSearch - Motor de Búsqueda Educativo
//!
//! DinoSearch es un motor de búsqueda completo implementado en Rust
//! con capacidades de crawling, indexación y búsqueda vectorial.
//!
//! ## Módulos principales:
//! - `api`: API REST con Axum
//! - `crawler`: Sistema de crawling distribuido
//! - `indexer`: Motor de indexación full-text y vectorial
//! - `query`: Procesador de consultas híbrido
//! - `ranking`: Algoritmos de ranking (PageRank, multi-señal)

pub mod request;
pub mod spider;
pub mod parser;
pub mod error;
pub mod config;
pub mod database;
pub mod analyzer;
pub mod indexer;
pub mod crawler;
pub mod ranking;
pub mod query;
pub mod api;

// Re-exports principales
pub use error::{DinoSearchError, Result};
pub use config::Config;
pub use database::DatabasePool;
pub use api::{create_router, AppState, ApiDoc};
