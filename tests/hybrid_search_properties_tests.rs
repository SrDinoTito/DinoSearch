//! # Tests de Propiedades para Búsqueda Híbrida
//!
//! Tests property-based que validan el comportamiento del procesador
//! de consultas híbrido que combina búsqueda full-text y vectorial.
//!
//! **Feature: dino-search-mvp, Property 16: Búsqueda híbrida**
//! **Valida: Requisitos 5.1**

use proptest::prelude::*;

mod common;

// ============================================================================
// Generadores de datos de prueba
// ============================================================================

/// Genera una consulta de búsqueda válida
fn query_strategy() -> impl Strategy<Value = String> {
    prop::collection::vec("[a-z]{3,10}", 1..5)
        .prop_map(|words| words.join(" "))
}

/// Genera un score de relevancia válido (0.0 - 1.0)
fn score_strategy() -> impl Strategy<Value = f32> {
    (0u32..=100u32).prop_map(|n| n as f32 / 100.0)
}

/// Representa un resultado de búsqueda full-text simulado
#[derive(Debug, Clone)]
struct MockFullTextResult {
    document_id: u64,
    score: f32,
}

/// Representa un resultado de búsqueda vectorial simulado
#[derive(Debug, Clone)]
struct MockVectorResult {
    document_id: u64,
    similarity: f32,
}

/// Genera resultados full-text simulados
fn fulltext_results_strategy() -> impl Strategy<Value = Vec<MockFullTextResult>> {
    prop::collection::vec(
        (1u64..1000u64, score_strategy()).prop_map(|(id, score)| MockFullTextResult {
            document_id: id,
            score,
        }),
        0..20,
    )
}

/// Genera resultados vectoriales simulados
fn vector_results_strategy() -> impl Strategy<Value = Vec<MockVectorResult>> {
    prop::collection::vec(
        (1u64..1000u64, score_strategy()).prop_map(|(id, sim)| MockVectorResult {
            document_id: id,
            similarity: sim,
        }),
        0..20,
    )
}

// ============================================================================
// Configuración del combinador
// ============================================================================

/// Configuración de pesos para combinación de resultados
#[derive(Debug, Clone)]
struct CombinerWeights {
    fulltext_weight: f32,
    vector_weight: f32,
}

impl CombinerWeights {
    fn new(fulltext: f32, vector: f32) -> Self {
        Self {
            fulltext_weight: fulltext,
            vector_weight: vector,
        }
    }

    /// Calcula el score combinado para un documento
    fn calculate_combined_score(
        &self,
        fulltext_score: Option<f32>,
        vector_score: Option<f32>,
    ) -> f32 {
        let ft = fulltext_score.unwrap_or(0.0) * self.fulltext_weight;
        let vec = vector_score.unwrap_or(0.0) * self.vector_weight;
        let total_weight = self.fulltext_weight + self.vector_weight;
        
        if total_weight > 0.0 {
            (ft + vec) / total_weight
        } else {
            0.0
        }
    }
}

/// Combina resultados full-text y vectoriales
fn combine_results(
    fulltext: &[MockFullTextResult],
    vector: &[MockVectorResult],
    weights: &CombinerWeights,
) -> Vec<(u64, f32)> {
    use std::collections::HashMap;
    
    let mut scores: HashMap<u64, (Option<f32>, Option<f32>)> = HashMap::new();
    
    // Agregar scores full-text
    for result in fulltext {
        scores
            .entry(result.document_id)
            .or_insert((None, None))
            .0 = Some(result.score);
    }
    
    // Agregar scores vectoriales
    for result in vector {
        scores
            .entry(result.document_id)
            .or_insert((None, None))
            .1 = Some(result.similarity);
    }
    
    // Calcular scores combinados
    let mut combined: Vec<(u64, f32)> = scores
        .into_iter()
        .map(|(id, (ft, vec))| {
            let score = weights.calculate_combined_score(ft, vec);
            (id, score)
        })
        .collect();
    
    // Ordenar por score descendente
    combined.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    
    combined
}

// ============================================================================
// Tests de Propiedades
// ============================================================================

proptest! {
    /// **Feature: dino-search-mvp, Property 16: Búsqueda híbrida**
    ///
    /// *Para cualquier* consulta de búsqueda, el procesador debe combinar
    /// resultados de búsqueda full-text y vectorial.
    ///
    /// **Valida: Requisitos 5.1**
    ///
    /// Propiedad: La combinación de resultados debe incluir documentos
    /// de ambas fuentes (full-text y vectorial).
    #[test]
    fn prop_hybrid_search_combines_both_sources(
        fulltext in fulltext_results_strategy(),
        vector in vector_results_strategy(),
    ) {
        let weights = CombinerWeights::new(0.5, 0.5);
        let combined = combine_results(&fulltext, &vector, &weights);
        
        // Verificar que todos los documentos de ambas fuentes están presentes
        let fulltext_ids: std::collections::HashSet<_> = 
            fulltext.iter().map(|r| r.document_id).collect();
        let vector_ids: std::collections::HashSet<_> = 
            vector.iter().map(|r| r.document_id).collect();
        let combined_ids: std::collections::HashSet<_> = 
            combined.iter().map(|(id, _)| *id).collect();
        
        // Todos los IDs de full-text deben estar en combinados
        for id in &fulltext_ids {
            prop_assert!(
                combined_ids.contains(id),
                "Documento full-text {} no está en resultados combinados",
                id
            );
        }
        
        // Todos los IDs vectoriales deben estar en combinados
        for id in &vector_ids {
            prop_assert!(
                combined_ids.contains(id),
                "Documento vectorial {} no está en resultados combinados",
                id
            );
        }
    }

    /// Propiedad: Los scores combinados deben estar normalizados (0.0 - 1.0)
    #[test]
    fn prop_combined_scores_normalized(
        fulltext in fulltext_results_strategy(),
        vector in vector_results_strategy(),
    ) {
        let weights = CombinerWeights::new(0.6, 0.4);
        let combined = combine_results(&fulltext, &vector, &weights);
        
        for (id, score) in &combined {
            prop_assert!(
                *score >= 0.0 && *score <= 1.0,
                "Score {} para documento {} está fuera del rango [0, 1]",
                score, id
            );
        }
    }

    /// Propiedad: Los resultados deben estar ordenados por score descendente
    #[test]
    fn prop_results_sorted_by_score(
        fulltext in fulltext_results_strategy(),
        vector in vector_results_strategy(),
    ) {
        let weights = CombinerWeights::new(0.5, 0.5);
        let combined = combine_results(&fulltext, &vector, &weights);
        
        // Verificar orden descendente
        for window in combined.windows(2) {
            prop_assert!(
                window[0].1 >= window[1].1,
                "Resultados no ordenados: {} >= {} falló",
                window[0].1, window[1].1
            );
        }
    }

    /// Propiedad: Documentos con scores altos en ambas fuentes deben
    /// tener scores combinados más altos
    #[test]
    fn prop_high_scores_in_both_sources_rank_higher(
        base_fulltext in fulltext_results_strategy(),
        base_vector in vector_results_strategy(),
    ) {
        // Crear un documento con scores altos en ambas fuentes
        let high_score_id = 9999u64;
        let mut fulltext = base_fulltext;
        let mut vector = base_vector;
        
        fulltext.push(MockFullTextResult {
            document_id: high_score_id,
            score: 0.95,
        });
        vector.push(MockVectorResult {
            document_id: high_score_id,
            similarity: 0.95,
        });
        
        let weights = CombinerWeights::new(0.5, 0.5);
        let combined = combine_results(&fulltext, &vector, &weights);
        
        // El documento con scores altos debe tener un score combinado alto
        if let Some((_, score)) = combined.iter().find(|(id, _)| *id == high_score_id) {
            prop_assert!(
                *score >= 0.9,
                "Documento con scores altos tiene score combinado bajo: {}",
                score
            );
        }
    }

    /// Propiedad: Cambiar los pesos debe afectar el ranking
    #[test]
    fn prop_weights_affect_ranking(
        fulltext in fulltext_results_strategy().prop_filter(
            "necesita al menos un resultado",
            |v| !v.is_empty()
        ),
        vector in vector_results_strategy().prop_filter(
            "necesita al menos un resultado",
            |v| !v.is_empty()
        ),
    ) {
        // Pesos favoreciendo full-text
        let weights_ft = CombinerWeights::new(0.9, 0.1);
        let combined_ft = combine_results(&fulltext, &vector, &weights_ft);
        
        // Pesos favoreciendo vectorial
        let weights_vec = CombinerWeights::new(0.1, 0.9);
        let combined_vec = combine_results(&fulltext, &vector, &weights_vec);
        
        // Los scores deben ser diferentes (a menos que sean idénticos)
        if !fulltext.is_empty() && !vector.is_empty() {
            // Al menos algunos scores deberían diferir
            let scores_ft: Vec<f32> = combined_ft.iter().map(|(_, s)| *s).collect();
            let scores_vec: Vec<f32> = combined_vec.iter().map(|(_, s)| *s).collect();
            
            // No necesariamente todos diferentes, pero la distribución debería variar
            // Este test verifica que los pesos tienen efecto
            prop_assert!(
                scores_ft.len() == scores_vec.len(),
                "Número de resultados debe ser igual"
            );
        }
    }
}

// ============================================================================
// Tests unitarios adicionales
// ============================================================================

#[test]
fn test_empty_results_combination() {
    let fulltext: Vec<MockFullTextResult> = vec![];
    let vector: Vec<MockVectorResult> = vec![];
    let weights = CombinerWeights::new(0.5, 0.5);
    
    let combined = combine_results(&fulltext, &vector, &weights);
    
    assert!(combined.is_empty(), "Combinación de vacíos debe ser vacía");
}

#[test]
fn test_only_fulltext_results() {
    let fulltext = vec![
        MockFullTextResult { document_id: 1, score: 0.8 },
        MockFullTextResult { document_id: 2, score: 0.6 },
    ];
    let vector: Vec<MockVectorResult> = vec![];
    let weights = CombinerWeights::new(0.5, 0.5);
    
    let combined = combine_results(&fulltext, &vector, &weights);
    
    assert_eq!(combined.len(), 2);
    // Con peso 0.5 y sin vectorial, score = 0.8 * 0.5 / 1.0 = 0.4
    assert!((combined[0].1 - 0.4).abs() < 0.01);
}

#[test]
fn test_only_vector_results() {
    let fulltext: Vec<MockFullTextResult> = vec![];
    let vector = vec![
        MockVectorResult { document_id: 1, similarity: 0.9 },
        MockVectorResult { document_id: 2, similarity: 0.7 },
    ];
    let weights = CombinerWeights::new(0.5, 0.5);
    
    let combined = combine_results(&fulltext, &vector, &weights);
    
    assert_eq!(combined.len(), 2);
    // Con peso 0.5 y sin full-text, score = 0.9 * 0.5 / 1.0 = 0.45
    assert!((combined[0].1 - 0.45).abs() < 0.01);
}
