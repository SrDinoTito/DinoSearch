//! # Módulo de Base de Datos
//!
//! Este módulo proporciona la capa de acceso a datos para PostgreSQL.
//!
//! ## Componentes principales:
//! - `connection`: Pool de conexiones y funciones de conexión
//! - `models`: Modelos de datos
//! - `repositories`: Repositorios con operaciones CRUD
//!
//! ## Ejemplo de uso:
//! ```rust,ignore
//! use dino_search::database::{create_pool, Document, DocumentRepository};
//! use dino_search::config::DatabaseConfig;
//!
//! let config = DatabaseConfig::from_env()?;
//! let pool = create_pool(&config).await?;
//! let repo = DocumentRepository::new(pool.clone());
//! ```

pub mod connection;
pub mod models;
pub mod repositories;

pub use connection::{DatabasePool, create_pool, run_migrations};
pub use models::*;
pub use repositories::*;
