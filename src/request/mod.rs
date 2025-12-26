//! # Request Module
//!
//! Este módulo maneja las peticiones HTTP para el web crawler.
//!
//! ## Componentes principales:
//! - `fetch_url`: Función para obtener contenido de URLs
//!
//! ## Ejemplo de uso:
//! ```rust,ignore
//! use dino_search::request::fetch_url;
//!
//! let content = fetch_url("https://example.com").await?;
//! ```

pub mod req;
pub use req::fetch_url;