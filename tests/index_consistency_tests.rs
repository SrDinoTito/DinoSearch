//! # Tests de Propiedad: Consistencia de Índices
//!
//! **Feature: dino-search-mvp, Property 14: Consistencia de índices**
//! **Valida: Requisitos 4.4**
//!
//! Verifica que para cualquier actualización de contenido, todos los índices
//! relacionados se mantienen sincronizados.
//!
//! Nota: Estos tests verifican la lógica de consistencia sin requerir BD real.

use dino_search::database::models::Document;
use dino_search::indexer::{FullTextIndexer, VectorIndexer};
use proptest::prelude::*;
use uuid::Uuid;
use std::collections::HashSet;

/// Generador de pares de documentos (original y actualizado)
fn document_update_strategy() -> impl Strategy<Value = (Document, Document)> {
    (
        "[a-z]{10,30}",
        "[A-Za-z ]{10,50}",
        "[A-Za-z0-9 .,!?]{50,200}",
        "[A-Za-z ]{10,50}",
        "[A-Za-z0-9 .,!?]{50,200}",
    )
        .prop_map(|(url, title1, content1, title2, content2)| {
            let id = Uuid::new_v4();
            let base_url = format!("https://example.com/{}", url);
            
            let doc1 = Document {
                id,
                url: base_url.clone(),
                title: Some(title1),
                content: Some(content1),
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
            };

            let doc2 = Document {
                id,
                url: base_url,
                title: Some(title2),
                content: Some(content2),
                content_embedding: None,
                ..doc1.clone()
            };

            (doc1, doc2)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// **Feature: dino-search-mvp, Property 14: Consistencia de índices**
    /// **Valida: Requisitos 4.4**
    ///
    /// Propiedad: Para cualquier actualización de documento, los índices
    /// full-text y vectoriales deben reflejar el contenido actualizado,
    /// no el contenido anterior.
    #[test]
    fn prop_index_consistency_on_update(
        (original, updated) in document_update_strategy()
    ) {
        // Extraer términos del documento original
        let original_terms: HashSet<String> = FullTextIndexer::extract_terms(
            original.content.as_deref().unwrap_or("")
        ).into_iter().collect();
        
        // Extraer términos del documento actualizado
        let updated_terms: HashSet<String> = FullTextIndexer::extract_terms(
            updated.content.as_deref().unwrap_or("")
        ).into_iter().collect();
        
        // Generar embeddings
        let original_embedding = VectorIndexer::generate_embedding(
            original.content.as_deref().unwrap_or("")
        );
        let updated_embedding = VectorIndexer::generate_embedding(
            updated.content.as_deref().unwrap_or("")
        );
        
        // Propiedad: Si el contenido cambió, los índices deben ser diferentes
        if original.content != updated.content {
            // Los términos o embeddings deben ser diferentes
            let terms_different = original_terms != updated_terms;
            let embeddings_different = original_embedding != updated_embedding;
            
            prop_assert!(
                terms_different || embeddings_different,
                "Si el contenido cambió, al menos uno de los índices debe cambiar"
            );
        }
        
        // Propiedad: Los índices actualizados deben ser válidos
        prop_assert!(!updated_terms.is_empty(),
            "El documento actualizado debe tener términos indexables");
        prop_assert!(!updated_embedding.is_empty(),
            "El documento actualizado debe tener embedding");
    }

    /// Propiedad: La re-indexación debe ser idempotente
    #[test]
    fn prop_reindex_idempotent(document in document_update_strategy().prop_map(|(d, _)| d)) {
        let content = document.content.as_deref().unwrap_or("");
        
        // Indexar dos veces
        let terms1: HashSet<String> = FullTextIndexer::extract_terms(content)
            .into_iter().collect();
        let terms2: HashSet<String> = FullTextIndexer::extract_terms(content)
            .into_iter().collect();
        
        let emb1 = VectorIndexer::generate_embedding(content);
        let emb2 = VectorIndexer::generate_embedding(content);
        
        // Propiedad: Re-indexar el mismo contenido debe dar el mismo resultado
        prop_assert_eq!(terms1, terms2, "La indexación full-text debe ser idempotente");
        prop_assert_eq!(emb1, emb2, "La generación de embeddings debe ser idempotente");
    }

    /// Propiedad: Los términos deben reflejar el contenido actual
    #[test]
    fn prop_terms_reflect_content(
        (original, updated) in document_update_strategy()
    ) {
        let original_content = original.content.as_deref().unwrap_or("");
        let updated_content = updated.content.as_deref().unwrap_or("");
        
        let original_terms = FullTextIndexer::extract_terms(original_content);
        let updated_terms = FullTextIndexer::extract_terms(updated_content);
        
        // Propiedad: Los términos deben provenir del contenido correspondiente
        for term in &original_terms {
            let term_lower = term.to_lowercase();
            prop_assert!(
                original_content.to_lowercase().contains(&term_lower) ||
                term.len() <= 2, // Permitir términos muy cortos que pueden ser stopwords
                "Término '{}' no encontrado en contenido original", term
            );
        }
        
        for term in &updated_terms {
            let term_lower = term.to_lowercase();
            prop_assert!(
                updated_content.to_lowercase().contains(&term_lower) ||
                term.len() <= 2,
                "Término '{}' no encontrado en contenido actualizado", term
            );
        }
    }
}

#[test]
fn test_index_consistency_example() {
    // Test de ejemplo específico
    let original_content = "Original content with specific words like apple and banana";
    let updated_content = "Updated content with different words like orange and grape";
    
    // Indexar original
    let original_terms: HashSet<String> = FullTextIndexer::extract_terms(original_content)
        .into_iter()
        .collect();
    let original_embedding = VectorIndexer::generate_embedding(original_content);
    
    // Indexar actualizado
    let updated_terms: HashSet<String> = FullTextIndexer::extract_terms(updated_content)
        .into_iter()
        .collect();
    let updated_embedding = VectorIndexer::generate_embedding(updated_content);
    
    // Verificar que los índices son diferentes
    assert_ne!(original_terms, updated_terms, "Los términos deben cambiar");
    assert_ne!(original_embedding, updated_embedding, "Los embeddings deben cambiar");
    
    // Verificar que los términos reflejan el contenido correcto
    assert!(original_terms.iter().any(|t| t.to_lowercase().contains("apple") || 
                                         t.to_lowercase().contains("banana")));
    assert!(updated_terms.iter().any(|t| t.to_lowercase().contains("orange") || 
                                        t.to_lowercase().contains("grape")));
}
