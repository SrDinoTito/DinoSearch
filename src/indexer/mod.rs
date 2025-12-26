//! # Módulo de Indexación
//!
//! Este módulo implementa el motor de indexación full-text y vectorial.
//!
//! ## Componentes principales:
//! - `fulltext`: Indexador full-text con TF-IDF y BM25
//! - `vectorial`: Indexador vectorial para embeddings
//! - `term_processor`: Procesamiento y normalización de términos
//! - `scoring`: Cálculo de scores (TF-IDF, BM25)
//!
//! ## Ejemplo de uso:
//! ```rust,ignore
//! use dino_search::indexer::{FullTextIndexer, VectorIndexer};
//!
//! let fulltext_indexer = FullTextIndexer::new(pool.clone());
//! fulltext_indexer.index_document(&document).await?;
//! ```

pub mod fulltext;
pub mod vectorial;
pub mod term_processor;
pub mod scoring;

pub use fulltext::FullTextIndexer;
pub use vectorial::VectorIndexer;
pub use term_processor::TermProcessor;
pub use scoring::{TfIdfCalculator, Bm25Calculator};

use crate::error::Result;
use crate::database::models::Document;
use crate::database::DatabasePool;

/// Motor de indexación principal que coordina indexación full-text y vectorial
pub struct IndexEngine {
    fulltext_indexer: FullTextIndexer,
    vector_indexer: VectorIndexer,
}

impl IndexEngine {
    /// Crea una nueva instancia del motor de indexación
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            fulltext_indexer: FullTextIndexer::new(pool.clone()),
            vector_indexer: VectorIndexer::new(pool),
        }
    }

    /// Indexa un documento completo (full-text + vectorial)
    ///
    /// # Parámetros
    /// - `document`: Documento a indexar
    ///
    /// # Retorna
    /// `Result<()>` indicando éxito o error
    pub async fn index_document(&self, document: &Document) -> Result<()> {
        // Indexar full-text
        self.fulltext_indexer.index_document(document).await?;
        
        // Indexar vectorialmente
        self.vector_indexer.index_document(document).await?;
        
        Ok(())
    }

    /// Actualiza los índices de un documento existente
    pub async fn update_document(&self, document: &Document) -> Result<()> {
        // Eliminar índices antiguos
        self.fulltext_indexer.remove_document(&document.id).await?;
        self.vector_indexer.remove_document(&document.id).await?;
        
        // Re-indexar
        self.index_document(document).await?;
        
        Ok(())
    }

    /// Elimina todos los índices de un documento
    pub async fn remove_document(&self, document_id: &uuid::Uuid) -> Result<()> {
        self.fulltext_indexer.remove_document(document_id).await?;
        self.vector_indexer.remove_document(document_id).await?;
        Ok(())
    }
}
