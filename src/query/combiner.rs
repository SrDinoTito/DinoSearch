//! # Combinador de Resultados
//!
//! Combina resultados de búsqueda full-text y vectorial con ranking unificado.

use crate::database::models::{Document, SearchResult};
use crate::error::Result;
use crate::query::{FullTextResult, VectorResult};
use crate::ranking::RankingSystem;
use std::collections::HashMap;
use tracing::debug;
use uuid::Uuid;

/// Configuración del combinador de resultados
#[derive(Debug, Clone)]
pub struct CombinerConfig {
    /// Peso para resultados full-text (0.0 - 1.0)
    pub fulltext_weight: f32,
    /// Peso para resultados vectoriales (0.0 - 1.0)
    pub vector_weight: f32,
    /// Peso para autoridad de página (0.0 - 1.0)
    pub authority_weight: f32,
    /// Peso para frescura del contenido (0.0 - 1.0)
    pub freshness_weight: f32,
    /// Umbral mínimo de score para incluir resultado
    pub min_score_threshold: f32,
}

impl Default for CombinerConfig {
    fn default() -> Self {
        Self {
            fulltext_weight: 0.4,
            vector_weight: 0.3,
            authority_weight: 0.2,
            freshness_weight: 0.1,
            min_score_threshold: 0.01,
        }
    }
}

/// Combinador de resultados de búsqueda
pub struct ResultCombiner {
    config: CombinerConfig,
}

impl ResultCombiner {
    /// Crea una nueva instancia con configuración por defecto
    pub fn new() -> Self {
        Self {
            config: CombinerConfig::default(),
        }
    }

    /// Crea una instancia con configuración personalizada
    pub fn with_config(config: CombinerConfig) -> Self {
        Self { config }
    }

    /// Combina resultados full-text y vectoriales
    ///
    /// # Parámetros
    /// - `fulltext_results`: Resultados de búsqueda full-text
    /// - `vector_results`: Resultados de búsqueda vectorial
    /// - `ranking_system`: Sistema de ranking para scores adicionales
    ///
    /// # Retorna
    /// Vector de `SearchResult` ordenados por relevancia combinada
    pub async fn combine(
        &self,
        fulltext_results: Vec<FullTextResult>,
        vector_results: Vec<VectorResult>,
        _ranking_system: &RankingSystem,
    ) -> Result<Vec<SearchResult>> {
        debug!(
            "Combinando {} resultados full-text y {} vectoriales",
            fulltext_results.len(),
            vector_results.len()
        );

        // Crear mapa de scores combinados
        let mut combined_scores: HashMap<Uuid, CombinedScore> = HashMap::new();

        // Agregar scores full-text
        for result in fulltext_results {
            combined_scores
                .entry(result.document_id)
                .or_insert_with(CombinedScore::default)
                .fulltext_score = result.score;
        }

        // Agregar scores vectoriales
        for result in vector_results {
            combined_scores
                .entry(result.document_id)
                .or_insert_with(CombinedScore::default)
                .vector_score = result.similarity;
        }

        // Calcular scores finales
        let mut results: Vec<(Uuid, f32)> = combined_scores
            .into_iter()
            .map(|(id, scores)| {
                let final_score = self.calculate_final_score(&scores);
                (id, final_score)
            })
            .filter(|(_, score)| *score >= self.config.min_score_threshold)
            .collect();

        // Ordenar por score descendente
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        debug!("Resultados combinados: {}", results.len());

        // Convertir a SearchResult (placeholder - necesita cargar documentos)
        Ok(results
            .into_iter()
            .map(|(id, score)| SearchResult {
                document: Document::placeholder(id),
                relevance_score: score,
                snippet: String::new(),
                highlighted_terms: Vec::new(),
            })
            .collect())
    }

    /// Calcula el score final combinado
    fn calculate_final_score(&self, scores: &CombinedScore) -> f32 {
        // Normalizar scores individuales
        let ft_normalized = scores.fulltext_score.min(1.0);
        let vec_normalized = scores.vector_score.min(1.0);
        let auth_normalized = scores.authority_score.min(1.0);
        let fresh_normalized = scores.freshness_score.min(1.0);

        // Combinar con pesos
        let combined = ft_normalized * self.config.fulltext_weight
            + vec_normalized * self.config.vector_weight
            + auth_normalized * self.config.authority_weight
            + fresh_normalized * self.config.freshness_weight;

        // Normalizar resultado final
        let total_weight = self.config.fulltext_weight
            + self.config.vector_weight
            + self.config.authority_weight
            + self.config.freshness_weight;

        if total_weight > 0.0 {
            combined / total_weight
        } else {
            0.0
        }
    }
}

impl Default for ResultCombiner {
    fn default() -> Self {
        Self::new()
    }
}

/// Scores combinados para un documento
#[derive(Debug, Default)]
struct CombinedScore {
    fulltext_score: f32,
    vector_score: f32,
    authority_score: f32,
    freshness_score: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_final_score() {
        let combiner = ResultCombiner::new();
        let scores = CombinedScore {
            fulltext_score: 0.8,
            vector_score: 0.6,
            authority_score: 0.5,
            freshness_score: 0.9,
        };

        let final_score = combiner.calculate_final_score(&scores);
        assert!(final_score > 0.0 && final_score <= 1.0);
    }

    #[test]
    fn test_config_weights_sum() {
        let config = CombinerConfig::default();
        let total = config.fulltext_weight
            + config.vector_weight
            + config.authority_weight
            + config.freshness_weight;
        
        assert!((total - 1.0).abs() < 0.001);
    }
}
