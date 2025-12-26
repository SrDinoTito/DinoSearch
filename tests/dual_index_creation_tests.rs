//! # Tests de Propiedad: Creación Dual de Índices
//!
//! **Feature: dino-search-mvp, Property 13: Creación dual de índices**
//! **Valida: Requisitos 4.3**
//!
//! Verifica que para cualquier contenido indexado, se crean tanto índices
//! full-text como vectoriales.
//!
//! Nota: Estos tests verifican la lógica de indexación sin requerir BD real.

use dino_search::database::models::Document;
use dino_search::indexer::{FullTextIndexer, VectorIndexer};
use proptest::prelude::*;
use uuid::Uuid;

/// Generador de documentos de prueba con contenido aleatorio
fn document_strategy() -> impl Strategy<Value = Document> {
    (
        "[a-z]{10,30}",              // URL
        "[A-Za-z ]{10,50}",          // Título
        "[A-Za-z0-9 .,!?]{50,200}",  // Contenido
    )
        .prop_map(|(url, title, content)| {
            Document {
                id: Uuid::new_v4(),
                url: format!("https://example.com/{}", url),
                title: Some(title),
                content: Some(content),
                content_hash: None,
                language: Some("es".to_string()),
                crawled_at: chrono::Utc::now(),
                last_modified: None,
                status_code: Some(200),
                content_type: Some("text/html".to_string()),
                content_length: None,
                domain: Some("example.com".to_string()),
                path: None,
                meta_description: None,
                meta_keywords: None,
                canonical_url: None,
                word_count: None,
                readability_score: None,
                spam_score: 0.0,
                content_embedding: None,
            }
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// **Feature: dino-search-mvp, Property 13: Creación dual de índices**
    /// **Valida: Requisitos 4.3**
    ///
    /// Propiedad: Para cualquier documento con contenido válido,
    /// se deben generar tanto términos para índice full-text como embeddings vectoriales.
    #[test]
    fn prop_dual_index_creation(document in document_strategy()) {
        // Verificar que se generan términos para índice full-text
        let terms = FullTextIndexer::extract_terms(
            document.content.as_deref().unwrap_or("")
        );
        
        // Verificar que se puede generar embedding vectorial
        let embedding = VectorIndexer::generate_embedding(
            document.content.as_deref().unwrap_or("")
        );
        
        // Propiedad: Ambos índices deben poder generarse
        prop_assert!(!terms.is_empty(), 
            "Debe generar al menos un término para índice full-text");
        prop_assert!(!embedding.is_empty(),
            "Debe generar un embedding vectorial");
        prop_assert!(embedding.len() == 384,
            "El embedding debe tener dimensión 384");
    }

    /// Propiedad: Los términos extraídos deben ser consistentes
    #[test]
    fn prop_fulltext_terms_consistency(document in document_strategy()) {
        let content = document.content.as_deref().unwrap_or("");
        
        // Extraer términos dos veces
        let terms1 = FullTextIndexer::extract_terms(content);
        let terms2 = FullTextIndexer::extract_terms(content);
        
        // Propiedad: La extracción debe ser determinista
        prop_assert_eq!(terms1.len(), terms2.len(),
            "La extracción de términos debe ser determinista");
    }

    /// Propiedad: Los embeddings deben tener magnitud válida
    #[test]
    fn prop_embedding_valid_magnitude(document in document_strategy()) {
        let content = document.content.as_deref().unwrap_or("");
        let embedding = VectorIndexer::generate_embedding(content);
        
        // Calcular magnitud del vector
        let magnitude: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        
        // Propiedad: La magnitud debe ser finita y no cero
        prop_assert!(magnitude.is_finite(), "La magnitud debe ser finita");
        prop_assert!(magnitude > 0.0 || content.trim().is_empty(),
            "La magnitud debe ser > 0 para contenido no vacío");
    }
}

#[test]
fn test_dual_index_creation_example() {
    // Test de ejemplo específico para verificar la propiedad
    let document = Document {
        id: Uuid::new_v4(),
        url: "https://example.com/test".to_string(),
        title: Some("Test Document".to_string()),
        content: Some("This is a test document with some content for indexing".to_string()),
        content_hash: None,
        language: Some("en".to_string()),
        crawled_at: chrono::Utc::now(),
        last_modified: None,
        status_code: Some(200),
        content_type: Some("text/html".to_string()),
        content_length: None,
        domain: Some("example.com".to_string()),
        path: None,
        meta_description: None,
        meta_keywords: None,
        canonical_url: None,
        word_count: None,
        readability_score: None,
        spam_score: 0.0,
        content_embedding: None,
    };

    // Verificar índice full-text
    let terms = FullTextIndexer::extract_terms(document.content.as_deref().unwrap());
    assert!(!terms.is_empty(), "Debe generar términos full-text");

    // Verificar índice vectorial
    let embedding = VectorIndexer::generate_embedding(document.content.as_deref().unwrap());
    assert!(!embedding.is_empty(), "Debe generar embedding vectorial");
}
