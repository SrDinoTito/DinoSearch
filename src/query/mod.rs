//! # Módulo de Procesamiento de Consultas
//!
//! Este módulo implementa el procesador de consultas híbrido que combina
//! búsqueda full-text y vectorial para obtener resultados relevantes.
//!
//! ## Componentes principales:
//! - `parser`: Análisis y normalización de consultas
//! - `fulltext_search`: Búsqueda usando índice invertido
//! - `vector_search`: Búsqueda por similitud semántica
//! - `combiner`: Combinación de resultados con ranking unificado
//! - `suggestions`: Detección de consultas ambiguas y sugerencias
//!
//! ## Ejemplo de uso:
//! ```rust,ignore
//! use dino_search::query::QueryProcessor;
//!
//! let processor = QueryProcessor::new(pool);
//! let response = processor.search("rust programming").await?;
//! ```

pub mod parser;
pub mod fulltext_search;
pub mod vector_search;
pub mod combiner;
pub mod suggestions;

pub use parser::{QueryParser, ParsedQuery};
pub use fulltext_search::{FullTextSearcher, FullTextResult};
pub use vector_search::{VectorSearcher, VectorResult};
pub use combiner::{ResultCombiner, CombinerConfig};
pub use suggestions::SuggestionEngine;

use crate::database::DatabasePool;
use crate::database::models::{SearchQuery, SearchResponse, SearchResult, Pagination};
use crate::error::Result;
use crate::ranking::RankingSystem;
use std::time::Instant;
use tracing::info;

/// Procesador de consultas híbrido principal
///
/// Coordina búsqueda full-text y vectorial, combinando resultados
/// con un sistema de ranking multi-señal.
pub struct QueryProcessor {
    #[allow(dead_code)]
    pool: DatabasePool,
    parser: QueryParser,
    fulltext_searcher: FullTextSearcher,
    vector_searcher: VectorSearcher,
    combiner: ResultCombiner,
    suggestion_engine: SuggestionEngine,
    ranking_system: RankingSystem,
}

impl QueryProcessor {
    /// Crea una nueva instancia del procesador de consultas
    pub fn new(pool: DatabasePool) -> Self {
        info!("Inicializando procesador de consultas híbrido");
        
        Self {
            parser: QueryParser::new(),
            fulltext_searcher: FullTextSearcher::new(pool.clone()),
            vector_searcher: VectorSearcher::new(pool.clone()),
            combiner: ResultCombiner::new(),
            suggestion_engine: SuggestionEngine::new(pool.clone()),
            ranking_system: RankingSystem::new(pool.clone()),
            pool,
        }
    }

    /// Ejecuta una búsqueda híbrida
    ///
    /// # Parámetros
    /// - `query`: Consulta de búsqueda con filtros y paginación
    ///
    /// # Retorna
    /// `SearchResponse` con resultados combinados y ordenados
    pub async fn search(&self, query: SearchQuery) -> Result<SearchResponse> {
        let start = Instant::now();
        info!("Procesando consulta: {}", query.query);

        // Parsear y analizar la consulta
        let parsed = self.parser.parse(&query.query);
        
        // Ejecutar búsquedas en paralelo
        let (fulltext_results, vector_results) = tokio::join!(
            self.fulltext_searcher.search(&parsed, &query.filters),
            self.vector_searcher.search(&parsed, &query.filters)
        );

        // Combinar resultados
        let combined = self.combiner.combine(
            fulltext_results?,
            vector_results?,
            &self.ranking_system,
        ).await?;

        // Aplicar paginación
        let pagination = query.pagination.unwrap_or_default();
        let total_results = combined.len() as i64;
        let paginated = self.apply_pagination(combined, &pagination);

        // Generar sugerencias si la consulta es ambigua
        let suggestions = self.suggestion_engine
            .generate_suggestions(&parsed)
            .await
            .ok();

        let query_time_ms = start.elapsed().as_millis() as u64;
        info!("Consulta completada en {}ms, {} resultados", query_time_ms, total_results);

        Ok(SearchResponse {
            results: paginated,
            total_results,
            query_time_ms,
            suggestions,
            pagination,
        })
    }

    /// Aplica paginación a los resultados
    fn apply_pagination(
        &self,
        results: Vec<SearchResult>,
        pagination: &Pagination,
    ) -> Vec<SearchResult> {
        let offset = ((pagination.page - 1) * pagination.page_size) as usize;
        let limit = pagination.page_size as usize;
        
        results.into_iter()
            .skip(offset)
            .take(limit)
            .collect()
    }
}
