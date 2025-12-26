//! # Spider Module
//!
//! Este módulo contiene la implementación del web crawler que navega
//! por páginas web extrayendo enlaces y contenido.
//!
//! ## Componentes principales:
//! - `Spiders`: Crawler principal que gestiona el proceso de crawling
//!
//! ## Ejemplo de uso:
//! ```rust,ignore
//! use dino_search::spider::Spiders;
//!
//! let mut spider = Spiders::new("https://example.com", 3, Some(100));
//! spider.crawl().await?;
//! spider.show_results();
//! ```

pub mod spiders;

pub use spiders::Spiders;