//! # Módulo de Repositorios
//!
//! Contiene todos los repositorios con operaciones CRUD.

mod document_repo;
mod crawl_repo;
mod domain_repo;
mod search_repo;

pub use document_repo::*;
pub use crawl_repo::*;
pub use domain_repo::*;
pub use search_repo::*;
