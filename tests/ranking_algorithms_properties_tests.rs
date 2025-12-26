//! # Tests de Propiedades para Algoritmos de Ranking
//!
//! Tests property-based que validan el comportamiento de los algoritmos
//! de ranking (TF-IDF, BM25) usados para calcular relevancia.
//!
//! **Feature: dino-search-mvp, Property 17: Algoritmos de ranking**
//! **Valida: Requisitos 5.2**

use proptest::prelude::*;

mod common;

// ============================================================================
// Implementación de algoritmos de ranking para testing
// ============================================================================

/// Calcula TF-IDF score
///
/// TF-IDF = TF * IDF
/// donde:
/// - TF = frecuencia del término en el documento
/// - IDF = log(N / df) donde N es total de docs y df es doc frequency
fn calculate_tfidf(term_frequency: i32, doc_frequency: i32, total_docs: i64) -> f32 {
    if term_frequency <= 0 || doc_frequency <= 0 || total_docs <= 0 {
        return 0.0;
    }

    let tf = term_frequency as f32;
    let idf = ((total_docs as f32) / (doc_frequency as f32)).ln();
    
    tf * idf.max(0.0)
}

/// Calcula BM25 score
///
/// BM25 es una función de ranking probabilística que mejora TF-IDF
/// considerando la longitud del documento.
fn calculate_bm25(
    term_frequency: i32,
    doc_length: i32,
    avg_doc_length: f32,
    doc_frequency: i32,
    total_docs: i64,
    k1: f32,
    b: f32,
) -> f32 {
    if term_frequency <= 0 || doc_frequency <= 0 || total_docs <= 0 {
        return 0.0;
    }

    let tf = term_frequency as f32;
    let dl = doc_length as f32;
    let avgdl = avg_doc_length;
    let n = total_docs as f32;
    let df = doc_frequency as f32;

    // IDF component
    let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
    
    // TF component con normalización por longitud
    let tf_component = (tf * (k1 + 1.0)) / (tf + k1 * (1.0 - b + b * (dl / avgdl)));
    
    idf.max(0.0) * tf_component
}

// ============================================================================
// Generadores de datos de prueba
// ============================================================================

/// Genera frecuencia de término válida
fn term_frequency_strategy() -> impl Strategy<Value = i32> {
    1..100i32
}

/// Genera frecuencia de documento válida
fn doc_frequency_strategy() -> impl Strategy<Value = i32> {
    1..1000i32
}

/// Genera total de documentos válido
fn total_docs_strategy() -> impl Strategy<Value = i64> {
    1..100000i64
}

/// Genera longitud de documento válida
fn doc_length_strategy() -> impl Strategy<Value = i32> {
    10..10000i32
}

/// Genera longitud promedio de documento válida
fn avg_doc_length_strategy() -> impl Strategy<Value = f32> {
    (100u32..5000u32).prop_map(|n| n as f32)
}

// ============================================================================
// Tests de Propiedades para TF-IDF
// ============================================================================

proptest! {
    /// **Feature: dino-search-mvp, Property 17: Algoritmos de ranking**
    ///
    /// *Para cualquier* conjunto de resultados, las puntuaciones deben
    /// calcularse usando algoritmos de relevancia apropiados.
    ///
    /// **Valida: Requisitos 5.2**
    ///
    /// Propiedad: TF-IDF debe ser no negativo
    #[test]
    fn prop_tfidf_non_negative(
        tf in term_frequency_strategy(),
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        let score = calculate_tfidf(tf, df, total);
        prop_assert!(
            score >= 0.0,
            "TF-IDF debe ser no negativo, pero fue: {}",
            score
        );
    }

    /// Propiedad: Mayor frecuencia de término debe resultar en mayor TF-IDF
    #[test]
    fn prop_tfidf_increases_with_term_frequency(
        tf1 in 1..50i32,
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        let tf2 = tf1 + 10; // tf2 > tf1
        
        let score1 = calculate_tfidf(tf1, df, total);
        let score2 = calculate_tfidf(tf2, df, total);
        
        prop_assert!(
            score2 >= score1,
            "TF-IDF con mayor TF ({}) debe ser >= que con menor TF ({}): {} vs {}",
            tf2, tf1, score2, score1
        );
    }

    /// Propiedad: Términos más raros (menor df) deben tener mayor IDF
    #[test]
    fn prop_tfidf_rare_terms_higher_idf(
        tf in term_frequency_strategy(),
        df1 in 1..100i32,
        total in 1000..10000i64,
    ) {
        let df2 = df1 + 100; // df2 > df1 (término más común)
        
        // Asegurar que df2 < total
        prop_assume!(df2 < total as i32);
        
        let score1 = calculate_tfidf(tf, df1, total);
        let score2 = calculate_tfidf(tf, df2, total);
        
        prop_assert!(
            score1 >= score2,
            "Término raro (df={}) debe tener score >= que común (df={}): {} vs {}",
            df1, df2, score1, score2
        );
    }

    /// Propiedad: TF-IDF con frecuencia cero debe ser cero
    #[test]
    fn prop_tfidf_zero_frequency_is_zero(
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        let score = calculate_tfidf(0, df, total);
        prop_assert!(
            score == 0.0,
            "TF-IDF con TF=0 debe ser 0, pero fue: {}",
            score
        );
    }
}

// ============================================================================
// Tests de Propiedades para BM25
// ============================================================================

proptest! {
    /// Propiedad: BM25 debe ser no negativo
    #[test]
    fn prop_bm25_non_negative(
        tf in term_frequency_strategy(),
        doc_len in doc_length_strategy(),
        avg_len in avg_doc_length_strategy(),
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        // Asegurar que df <= total
        prop_assume!(df <= total as i32);
        
        let score = calculate_bm25(tf, doc_len, avg_len, df, total, 1.2, 0.75);
        prop_assert!(
            score >= 0.0,
            "BM25 debe ser no negativo, pero fue: {}",
            score
        );
    }

    /// Propiedad: BM25 debe aumentar con mayor frecuencia de término
    #[test]
    fn prop_bm25_increases_with_term_frequency(
        tf1 in 1..50i32,
        doc_len in doc_length_strategy(),
        avg_len in avg_doc_length_strategy(),
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        prop_assume!(df <= total as i32);
        
        let tf2 = tf1 + 5;
        
        let score1 = calculate_bm25(tf1, doc_len, avg_len, df, total, 1.2, 0.75);
        let score2 = calculate_bm25(tf2, doc_len, avg_len, df, total, 1.2, 0.75);
        
        prop_assert!(
            score2 >= score1,
            "BM25 con mayor TF debe ser >= : {} vs {}",
            score2, score1
        );
    }

    /// Propiedad: Documentos más cortos deben tener scores más altos
    /// (dado el mismo TF, un documento corto tiene mayor densidad de término)
    #[test]
    fn prop_bm25_shorter_docs_higher_score(
        tf in term_frequency_strategy(),
        avg_len in avg_doc_length_strategy(),
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        prop_assume!(df <= total as i32);
        
        let short_doc = 100;
        let long_doc = 1000;
        
        let score_short = calculate_bm25(tf, short_doc, avg_len, df, total, 1.2, 0.75);
        let score_long = calculate_bm25(tf, long_doc, avg_len, df, total, 1.2, 0.75);
        
        prop_assert!(
            score_short >= score_long,
            "Documento corto debe tener score >= que largo: {} vs {}",
            score_short, score_long
        );
    }

    /// Propiedad: BM25 con b=0 no debe considerar longitud del documento
    #[test]
    fn prop_bm25_b_zero_ignores_length(
        tf in term_frequency_strategy(),
        avg_len in avg_doc_length_strategy(),
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        prop_assume!(df <= total as i32);
        
        let doc_len1 = 100;
        let doc_len2 = 1000;
        
        // Con b=0, la longitud no debería afectar
        let score1 = calculate_bm25(tf, doc_len1, avg_len, df, total, 1.2, 0.0);
        let score2 = calculate_bm25(tf, doc_len2, avg_len, df, total, 1.2, 0.0);
        
        prop_assert!(
            (score1 - score2).abs() < 0.001,
            "Con b=0, longitud no debe afectar: {} vs {}",
            score1, score2
        );
    }

    /// Propiedad: BM25 debe ser consistente (mismo input = mismo output)
    #[test]
    fn prop_bm25_deterministic(
        tf in term_frequency_strategy(),
        doc_len in doc_length_strategy(),
        avg_len in avg_doc_length_strategy(),
        df in doc_frequency_strategy(),
        total in total_docs_strategy(),
    ) {
        prop_assume!(df <= total as i32);
        
        let score1 = calculate_bm25(tf, doc_len, avg_len, df, total, 1.2, 0.75);
        let score2 = calculate_bm25(tf, doc_len, avg_len, df, total, 1.2, 0.75);
        
        prop_assert!(
            (score1 - score2).abs() < f32::EPSILON,
            "BM25 debe ser determinístico: {} vs {}",
            score1, score2
        );
    }
}

// ============================================================================
// Tests unitarios adicionales
// ============================================================================

#[test]
fn test_tfidf_basic_calculation() {
    // TF=5, DF=10, Total=1000
    // IDF = ln(1000/10) = ln(100) ≈ 4.605
    // TF-IDF = 5 * 4.605 ≈ 23.03
    let score = calculate_tfidf(5, 10, 1000);
    assert!((score - 23.03).abs() < 0.1);
}

#[test]
fn test_bm25_basic_calculation() {
    let score = calculate_bm25(5, 500, 500.0, 10, 1000, 1.2, 0.75);
    assert!(score > 0.0);
}

#[test]
fn test_tfidf_edge_cases() {
    // Todos los documentos contienen el término
    let score = calculate_tfidf(5, 1000, 1000);
    assert!(score >= 0.0); // IDF será 0, así que TF-IDF será 0
    
    // Un solo documento
    let score = calculate_tfidf(5, 1, 1);
    assert!(score >= 0.0);
}

#[test]
fn test_bm25_edge_cases() {
    // Documento muy corto
    let score = calculate_bm25(1, 10, 500.0, 1, 1000, 1.2, 0.75);
    assert!(score > 0.0);
    
    // Documento muy largo
    let score = calculate_bm25(1, 10000, 500.0, 1, 1000, 1.2, 0.75);
    assert!(score > 0.0);
}
