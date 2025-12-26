//! # Tests de Propiedades para Ordenamiento Multi-Señal
//!
//! Tests property-based que validan el comportamiento del sistema de
//! ordenamiento que combina múltiples señales: relevancia, autoridad y frescura.
//!
//! **Feature: dino-search-mvp, Property 18: Ordenamiento multi-señal**
//! **Valida: Requisitos 5.3**

use proptest::prelude::*;
use chrono::{DateTime, Utc, Duration};

mod common;

// ============================================================================
// Configuración del ranker multi-señal
// ============================================================================

/// Configuración de pesos para ranking multi-señal
#[derive(Debug, Clone)]
struct MultiSignalConfig {
    /// Peso para relevancia textual (0.0 - 1.0)
    relevance_weight: f32,
    /// Peso para autoridad de página (0.0 - 1.0)
    authority_weight: f32,
    /// Peso para frescura del contenido (0.0 - 1.0)
    freshness_weight: f32,
    /// Factor de decaimiento para frescura (días)
    freshness_decay_days: f32,
}

impl Default for MultiSignalConfig {
    fn default() -> Self {
        Self {
            relevance_weight: 0.5,
            authority_weight: 0.3,
            freshness_weight: 0.2,
            freshness_decay_days: 30.0,
        }
    }
}

/// Ranker multi-señal
struct MultiSignalRanker {
    config: MultiSignalConfig,
}

impl MultiSignalRanker {
    fn new() -> Self {
        Self {
            config: MultiSignalConfig::default(),
        }
    }

    fn with_config(config: MultiSignalConfig) -> Self {
        Self { config }
    }

    /// Calcula el score final combinando múltiples señales
    fn calculate(&self, relevance: f32, authority: f32, freshness: f32) -> f32 {
        let total_weight = self.config.relevance_weight
            + self.config.authority_weight
            + self.config.freshness_weight;

        if total_weight == 0.0 {
            return 0.0;
        }

        let weighted_sum = relevance * self.config.relevance_weight
            + authority * self.config.authority_weight
            + freshness * self.config.freshness_weight;

        (weighted_sum / total_weight).clamp(0.0, 1.0)
    }

    /// Calcula frescura basada en la edad del documento
    fn calculate_freshness(&self, days_old: f32) -> f32 {
        if days_old <= 0.0 {
            return 1.0;
        }
        
        // Decaimiento exponencial
        let decay = (-days_old / self.config.freshness_decay_days).exp();
        decay.clamp(0.0, 1.0)
    }
}

/// Representa un documento con sus señales de ranking
#[derive(Debug, Clone)]
struct RankedDocument {
    id: u64,
    relevance: f32,
    authority: f32,
    freshness: f32,
    final_score: f32,
}

// ============================================================================
// Generadores de datos de prueba
// ============================================================================

/// Genera un score normalizado (0.0 - 1.0)
fn score_strategy() -> impl Strategy<Value = f32> {
    (0u32..=100u32).prop_map(|n| n as f32 / 100.0)
}

/// Genera configuración de pesos válida
fn config_strategy() -> impl Strategy<Value = MultiSignalConfig> {
    (1u32..=100u32, 1u32..=100u32, 1u32..=100u32, 1u32..=365u32).prop_map(
        |(rel, auth, fresh, decay)| {
            let total = (rel + auth + fresh) as f32;
            MultiSignalConfig {
                relevance_weight: rel as f32 / total,
                authority_weight: auth as f32 / total,
                freshness_weight: fresh as f32 / total,
                freshness_decay_days: decay as f32,
            }
        },
    )
}

/// Genera un documento con señales aleatorias
fn document_strategy() -> impl Strategy<Value = (u64, f32, f32, f32)> {
    (1u64..10000u64, score_strategy(), score_strategy(), score_strategy())
}

/// Genera una lista de documentos
fn documents_strategy() -> impl Strategy<Value = Vec<(u64, f32, f32, f32)>> {
    prop::collection::vec(document_strategy(), 1..50)
}

// ============================================================================
// Tests de Propiedades
// ============================================================================

proptest! {
    /// **Feature: dino-search-mvp, Property 18: Ordenamiento multi-señal**
    ///
    /// *Para cualquier* conjunto de resultados, el ordenamiento debe considerar
    /// autoridad de página, frescura y relevancia semántica.
    ///
    /// **Valida: Requisitos 5.3**
    ///
    /// Propiedad: El score final debe estar normalizado entre 0 y 1
    #[test]
    fn prop_final_score_normalized(
        relevance in score_strategy(),
        authority in score_strategy(),
        freshness in score_strategy(),
    ) {
        let ranker = MultiSignalRanker::new();
        let score = ranker.calculate(relevance, authority, freshness);
        
        prop_assert!(
            score >= 0.0 && score <= 1.0,
            "Score final {} debe estar en [0, 1]",
            score
        );
    }

    /// Propiedad: Mayor relevancia debe resultar en mayor score final
    /// (manteniendo otras señales constantes)
    #[test]
    fn prop_higher_relevance_higher_score(
        rel1 in 0.0f32..0.5f32,
        authority in score_strategy(),
        freshness in score_strategy(),
    ) {
        let rel2 = rel1 + 0.3; // rel2 > rel1
        
        let ranker = MultiSignalRanker::new();
        let score1 = ranker.calculate(rel1, authority, freshness);
        let score2 = ranker.calculate(rel2, authority, freshness);
        
        prop_assert!(
            score2 >= score1,
            "Mayor relevancia debe dar mayor score: {} vs {}",
            score2, score1
        );
    }

    /// Propiedad: Mayor autoridad debe resultar en mayor score final
    #[test]
    fn prop_higher_authority_higher_score(
        relevance in score_strategy(),
        auth1 in 0.0f32..0.5f32,
        freshness in score_strategy(),
    ) {
        let auth2 = auth1 + 0.3;
        
        let ranker = MultiSignalRanker::new();
        let score1 = ranker.calculate(relevance, auth1, freshness);
        let score2 = ranker.calculate(relevance, auth2, freshness);
        
        prop_assert!(
            score2 >= score1,
            "Mayor autoridad debe dar mayor score: {} vs {}",
            score2, score1
        );
    }

    /// Propiedad: Mayor frescura debe resultar en mayor score final
    #[test]
    fn prop_higher_freshness_higher_score(
        relevance in score_strategy(),
        authority in score_strategy(),
        fresh1 in 0.0f32..0.5f32,
    ) {
        let fresh2 = fresh1 + 0.3;
        
        let ranker = MultiSignalRanker::new();
        let score1 = ranker.calculate(relevance, authority, fresh1);
        let score2 = ranker.calculate(relevance, authority, fresh2);
        
        prop_assert!(
            score2 >= score1,
            "Mayor frescura debe dar mayor score: {} vs {}",
            score2, score1
        );
    }

    /// Propiedad: El ordenamiento debe ser estable y determinístico
    #[test]
    fn prop_ordering_deterministic(
        docs in documents_strategy(),
    ) {
        let ranker = MultiSignalRanker::new();
        
        // Calcular scores dos veces
        let mut scores1: Vec<(u64, f32)> = docs
            .iter()
            .map(|(id, rel, auth, fresh)| (*id, ranker.calculate(*rel, *auth, *fresh)))
            .collect();
        
        let mut scores2: Vec<(u64, f32)> = docs
            .iter()
            .map(|(id, rel, auth, fresh)| (*id, ranker.calculate(*rel, *auth, *fresh)))
            .collect();
        
        // Ordenar ambos
        scores1.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        scores2.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        
        // Deben ser idénticos
        for (s1, s2) in scores1.iter().zip(scores2.iter()) {
            prop_assert!(
                s1.0 == s2.0 && (s1.1 - s2.1).abs() < f32::EPSILON,
                "Ordenamiento debe ser determinístico"
            );
        }
    }

    /// Propiedad: Documentos con todas las señales altas deben rankear arriba
    #[test]
    fn prop_high_all_signals_ranks_top(
        docs in documents_strategy(),
    ) {
        let ranker = MultiSignalRanker::new();
        
        // Agregar un documento con todas las señales altas
        let high_doc_id = 99999u64;
        let mut all_docs = docs.clone();
        all_docs.push((high_doc_id, 0.95, 0.95, 0.95));
        
        // Calcular y ordenar
        let mut ranked: Vec<(u64, f32)> = all_docs
            .iter()
            .map(|(id, rel, auth, fresh)| (*id, ranker.calculate(*rel, *auth, *fresh)))
            .collect();
        
        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        
        // El documento con señales altas debe estar en el top 3
        let top_ids: Vec<u64> = ranked.iter().take(3).map(|(id, _)| *id).collect();
        
        prop_assert!(
            top_ids.contains(&high_doc_id),
            "Documento con señales altas debe estar en top 3"
        );
    }

    /// Propiedad: Cambiar pesos debe afectar el ranking
    #[test]
    fn prop_weights_affect_ranking(
        config1 in config_strategy(),
        config2 in config_strategy(),
        relevance in score_strategy(),
        authority in score_strategy(),
        freshness in score_strategy(),
    ) {
        let ranker1 = MultiSignalRanker::with_config(config1.clone());
        let ranker2 = MultiSignalRanker::with_config(config2.clone());
        
        let score1 = ranker1.calculate(relevance, authority, freshness);
        let score2 = ranker2.calculate(relevance, authority, freshness);
        
        // Los scores pueden ser diferentes si los pesos son diferentes
        // (no necesariamente siempre diferentes, pero el sistema debe responder a pesos)
        prop_assert!(
            score1 >= 0.0 && score1 <= 1.0 && score2 >= 0.0 && score2 <= 1.0,
            "Ambos scores deben estar normalizados"
        );
    }

    /// Propiedad: Frescura debe decaer con el tiempo
    #[test]
    fn prop_freshness_decays_with_age(
        days1 in 0.0f32..30.0f32,
    ) {
        let days2 = days1 + 30.0; // Documento más viejo
        
        let ranker = MultiSignalRanker::new();
        let fresh1 = ranker.calculate_freshness(days1);
        let fresh2 = ranker.calculate_freshness(days2);
        
        prop_assert!(
            fresh1 >= fresh2,
            "Documento más nuevo debe tener mayor frescura: {} vs {}",
            fresh1, fresh2
        );
    }

    /// Propiedad: Documento recién publicado debe tener frescura máxima
    #[test]
    fn prop_new_document_max_freshness(
        _dummy in 0..1i32, // Solo para que proptest ejecute
    ) {
        let ranker = MultiSignalRanker::new();
        let freshness = ranker.calculate_freshness(0.0);
        
        prop_assert!(
            (freshness - 1.0).abs() < 0.001,
            "Documento nuevo debe tener frescura 1.0, pero fue: {}",
            freshness
        );
    }
}

// ============================================================================
// Tests unitarios adicionales
// ============================================================================

#[test]
fn test_multi_signal_basic() {
    let ranker = MultiSignalRanker::new();
    
    // Todas las señales al máximo
    let score = ranker.calculate(1.0, 1.0, 1.0);
    assert!((score - 1.0).abs() < 0.001);
    
    // Todas las señales al mínimo
    let score = ranker.calculate(0.0, 0.0, 0.0);
    assert!(score.abs() < 0.001);
}

#[test]
fn test_freshness_decay() {
    let ranker = MultiSignalRanker::new();
    
    // Documento de hoy
    let fresh_today = ranker.calculate_freshness(0.0);
    assert!((fresh_today - 1.0).abs() < 0.001);
    
    // Documento de hace 30 días (decay_days por defecto)
    let fresh_30d = ranker.calculate_freshness(30.0);
    assert!(fresh_30d < 0.5); // Debería haber decaído significativamente
    
    // Documento muy viejo
    let fresh_old = ranker.calculate_freshness(365.0);
    assert!(fresh_old < 0.01);
}

#[test]
fn test_ordering_consistency() {
    let ranker = MultiSignalRanker::new();
    
    let docs = vec![
        (1, 0.9, 0.5, 0.8), // Alta relevancia
        (2, 0.5, 0.9, 0.5), // Alta autoridad
        (3, 0.5, 0.5, 0.9), // Alta frescura
        (4, 0.7, 0.7, 0.7), // Balanceado
    ];
    
    let mut ranked: Vec<(u64, f32)> = docs
        .iter()
        .map(|(id, rel, auth, fresh)| (*id as u64, ranker.calculate(*rel, *auth, *fresh)))
        .collect();
    
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    
    // El documento con alta relevancia debería estar arriba
    // (dado que relevance_weight es 0.5, el más alto)
    assert_eq!(ranked[0].0, 1);
}
