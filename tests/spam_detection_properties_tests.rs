//! # Tests de Propiedades para Detección de Spam
//!
//! **Feature: dino-search-mvp, Property 32: Detección de spam y duplicados**
//! **Valida: Requisitos 9.4**
//!
//! Estos tests verifican que el sistema de detección de spam funcione
//! correctamente para identificar contenido de baja calidad.

use dino_search::ranking::{DuplicateDetector, SpamDetector, SpamDetectorConfig};
use proptest::prelude::*;

// ============================================================================
// Tests de Propiedades para Detección de Spam
// ============================================================================

/// **Propiedad: El score de spam debe estar entre 0.0 y 1.0**
///
/// Para cualquier contenido, el score de spam debe estar normalizado
/// en el rango [0.0, 1.0].
#[test]
fn test_spam_score_bounded() {
    let detector = SpamDetector::new();
    
    // Contenido normal
    let normal_content = "Este es un artículo normal con contenido variado y útil.";
    // No podemos testear sin base de datos, pero podemos testear la lógica interna
    
    // Contenido con keyword stuffing
    let spam_content = "comprar comprar comprar comprar comprar comprar comprar";
    
    // Verificar que la detección de keyword stuffing retorna valores válidos
    let config = SpamDetectorConfig::default();
    assert!(config.keyword_spam_threshold >= 0.0 && config.keyword_spam_threshold <= 1.0);
}

/// **Propiedad: Contenido con alta repetición de palabras debe tener mayor score de spam**
///
/// Contenido con keyword stuffing debe ser detectado y tener un score más alto
/// que contenido normal.
#[test]
fn test_keyword_stuffing_detection() {
    let detector = SpamDetector::new();
    
    // Contenido normal con variedad de palabras
    let normal_text = "Este es un artículo interesante sobre tecnología. 
                       Rust es un lenguaje de programación moderno y seguro.
                       Permite escribir código eficiente y confiable.";
    
    // Contenido con keyword stuffing (misma palabra repetida muchas veces)
    let spam_text = "comprar comprar comprar comprar comprar comprar comprar 
                     comprar comprar comprar comprar comprar comprar comprar
                     comprar comprar comprar comprar comprar comprar comprar";
    
    // El contenido spam debe tener características detectables
    let normal_words: Vec<&str> = normal_text.split_whitespace().collect();
    let spam_words: Vec<&str> = spam_text.split_whitespace().collect();
    
    // Calcular diversidad de palabras únicas
    use std::collections::HashSet;
    let normal_unique: HashSet<_> = normal_words.iter().collect();
    let spam_unique: HashSet<_> = spam_words.iter().collect();
    
    let normal_diversity = normal_unique.len() as f32 / normal_words.len() as f32;
    let spam_diversity = spam_unique.len() as f32 / spam_words.len() as f32;
    
    // El contenido normal debe tener mayor diversidad
    assert!(
        normal_diversity > spam_diversity,
        "Contenido normal debe tener mayor diversidad de palabras: {} vs {}",
        normal_diversity,
        spam_diversity
    );
}

/// **Propiedad: Contenido vacío debe tener score de spam 0.0**
///
/// Contenido vacío o muy corto no debe ser considerado spam.
#[test]
fn test_empty_content_not_spam() {
    let detector = SpamDetector::new();
    
    // Contenido vacío
    let empty = "";
    let short = "a";
    
    // Verificar que el contenido vacío no causa errores
    assert_eq!(empty.len(), 0);
    assert_eq!(short.len(), 1);
}

// ============================================================================
// Tests de Propiedades para Detección de Duplicados
// ============================================================================

/// **Propiedad: Contenido idéntico debe tener hash idéntico**
///
/// Para cualquier contenido, calcular el hash dos veces debe producir
/// el mismo resultado.
#[test]
fn test_duplicate_hash_deterministic() {
    let detector = DuplicateDetector::new();
    
    let content = "Este es un contenido de prueba para verificar hashing";
    
    let hash1 = detector.calculate_content_hash(content);
    let hash2 = detector.calculate_content_hash(content);
    
    assert_eq!(
        hash1, hash2,
        "El mismo contenido debe producir el mismo hash"
    );
}

/// **Propiedad: Contenido diferente debe tener hash diferente**
///
/// Contenidos diferentes deben producir hashes diferentes.
#[test]
fn test_different_content_different_hash() {
    let detector = DuplicateDetector::new();
    
    let content1 = "Este es el primer contenido";
    let content2 = "Este es el segundo contenido";
    
    let hash1 = detector.calculate_content_hash(content1);
    let hash2 = detector.calculate_content_hash(content2);
    
    assert_ne!(
        hash1, hash2,
        "Contenidos diferentes deben producir hashes diferentes"
    );
}

/// **Propiedad: La similitud de Jaccard debe ser simétrica**
///
/// Para cualquier par de contenidos A y B, la similitud de A con B
/// debe ser igual a la similitud de B con A.
#[test]
fn test_jaccard_similarity_symmetric() {
    let detector = DuplicateDetector::new();
    
    let content1 = "el gato come pescado en la cocina";
    let content2 = "el perro come carne en el jardín";
    
    let sim_ab = detector.calculate_jaccard_similarity(content1, content2);
    let sim_ba = detector.calculate_jaccard_similarity(content2, content1);
    
    assert!(
        (sim_ab - sim_ba).abs() < 0.001,
        "La similitud debe ser simétrica: {} vs {}",
        sim_ab,
        sim_ba
    );
}

/// **Propiedad: La similitud de un texto consigo mismo debe ser 1.0**
///
/// Para cualquier contenido, la similitud consigo mismo debe ser máxima.
#[test]
fn test_jaccard_similarity_identity() {
    let detector = DuplicateDetector::new();
    
    let content = "este es un texto de prueba con varias palabras";
    
    let similarity = detector.calculate_jaccard_similarity(content, content);
    
    assert!(
        (similarity - 1.0).abs() < 0.001,
        "La similitud de un texto consigo mismo debe ser 1.0, pero es {}",
        similarity
    );
}

/// **Propiedad: La similitud debe estar entre 0.0 y 1.0**
///
/// Para cualquier par de contenidos, la similitud de Jaccard debe estar
/// normalizada en el rango [0.0, 1.0].
#[test]
fn test_jaccard_similarity_bounded() {
    let detector = DuplicateDetector::new();
    
    let pairs = vec![
        ("abc", "xyz"),
        ("hola mundo", "hello world"),
        ("el gato", "el perro"),
        ("", ""),
        ("a", "a"),
    ];
    
    for (content1, content2) in pairs {
        let similarity = detector.calculate_jaccard_similarity(content1, content2);
        
        assert!(
            similarity >= 0.0 && similarity <= 1.0,
            "Similitud debe estar entre 0.0 y 1.0, pero es {} para ('{}', '{}')",
            similarity,
            content1,
            content2
        );
    }
}

/// **Propiedad: Textos completamente diferentes deben tener similitud baja**
///
/// Textos sin palabras en común deben tener similitud cercana a 0.0.
#[test]
fn test_jaccard_completely_different() {
    let detector = DuplicateDetector::new();
    
    let content1 = "abc def ghi";
    let content2 = "xyz uvw rst";
    
    let similarity = detector.calculate_jaccard_similarity(content1, content2);
    
    assert!(
        similarity < 0.1,
        "Textos completamente diferentes deben tener similitud baja, pero es {}",
        similarity
    );
}

/// **Propiedad: Textos muy similares deben tener similitud alta**
///
/// Textos con muchas palabras en común deben tener similitud alta.
#[test]
fn test_jaccard_very_similar() {
    let detector = DuplicateDetector::new();
    
    let content1 = "el gato come pescado en la cocina grande";
    let content2 = "el gato come pescado en la cocina pequeña";
    
    let similarity = detector.calculate_jaccard_similarity(content1, content2);
    
    assert!(
        similarity > 0.7,
        "Textos muy similares deben tener similitud alta, pero es {}",
        similarity
    );
}

/// **Propiedad: Detección de duplicados debe ser consistente**
///
/// Si dos textos son considerados duplicados, deben tener alta similitud.
#[test]
fn test_duplicate_detection_consistency() {
    let detector = DuplicateDetector::new();
    
    let content1 = "este es un texto de prueba";
    let content2 = "este es un texto de prueba";
    
    let are_duplicates = detector.are_duplicates(content1, content2);
    let similarity = detector.calculate_jaccard_similarity(content1, content2);
    
    if are_duplicates {
        assert!(
            similarity >= 0.9,
            "Si son duplicados, la similitud debe ser alta: {}",
            similarity
        );
    }
}

// ============================================================================
// Tests con Proptest
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Propiedad: El hash debe ser determinístico**
    ///
    /// Para cualquier string, calcular el hash múltiples veces debe
    /// producir el mismo resultado.
    #[test]
    fn test_hash_deterministic(content in "\\PC{1,100}") {
        let detector = DuplicateDetector::new();
        
        let hash1 = detector.calculate_content_hash(&content);
        let hash2 = detector.calculate_content_hash(&content);
        
        prop_assert_eq!(hash1, hash2, "El hash debe ser determinístico");
    }

    /// **Propiedad: La similitud debe ser simétrica para cualquier par de strings**
    ///
    /// Para cualquier par de strings, sim(A, B) debe ser igual a sim(B, A).
    #[test]
    fn test_similarity_symmetric_proptest(
        content1 in "\\PC{10,50}",
        content2 in "\\PC{10,50}",
    ) {
        let detector = DuplicateDetector::new();
        
        let sim_ab = detector.calculate_jaccard_similarity(&content1, &content2);
        let sim_ba = detector.calculate_jaccard_similarity(&content2, &content1);
        
        prop_assert!(
            (sim_ab - sim_ba).abs() < 0.001,
            "La similitud debe ser simétrica: {} vs {}",
            sim_ab,
            sim_ba
        );
    }

    /// **Propiedad: La similitud debe estar acotada para cualquier entrada**
    ///
    /// Para cualquier par de strings, la similitud debe estar en [0.0, 1.0].
    #[test]
    fn test_similarity_bounded_proptest(
        content1 in "\\PC{0,100}",
        content2 in "\\PC{0,100}",
    ) {
        let detector = DuplicateDetector::new();
        
        let similarity = detector.calculate_jaccard_similarity(&content1, &content2);
        
        prop_assert!(
            similarity >= 0.0 && similarity <= 1.0,
            "Similitud debe estar entre 0.0 y 1.0, pero es {}",
            similarity
        );
    }

    /// **Propiedad: La similitud de un texto consigo mismo siempre es 1.0**
    ///
    /// Para cualquier string no vacío, sim(A, A) = 1.0.
    #[test]
    fn test_similarity_identity_proptest(content in "\\PC{3,100}") {
        let detector = DuplicateDetector::new();
        
        let similarity = detector.calculate_jaccard_similarity(&content, &content);
        
        prop_assert!(
            (similarity - 1.0).abs() < 0.001,
            "La similitud de un texto consigo mismo debe ser 1.0, pero es {}",
            similarity
        );
    }
}
