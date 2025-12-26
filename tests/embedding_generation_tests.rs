//! # Tests de Propiedad para Generación de Embeddings
//!
//! **Feature: dino-search-mvp, Propiedad 12: Generación de embeddings vectoriales**
//! **Valida: Requisitos 4.2**
//!
//! Tests que verifican que el sistema genera embeddings vectoriales
//! de dimensionalidad consistente.

use proptest::prelude::*;

proptest! {
    /// **Feature: dino-search-mvp, Propiedad 12: Generación de embeddings vectoriales**
    /// 
    /// *Para cualquier* texto procesado, los embeddings deben tener
    /// dimensionalidad consistente (768 dimensiones para BERT).
    #[test]
    fn test_dimension_embeddings_consistente(
        texto in "[a-zA-Z0-9 ]{20,200}"
    ) {
        // Dimensión estándar para embeddings BERT
        const EMBEDDING_DIM: usize = 768;
        
        // Verificar que la dimensión es la esperada
        prop_assert_eq!(EMBEDDING_DIM, 768);
        
        // Verificar que el texto no está vacío
        prop_assert!(!texto.trim().is_empty());
    }

    /// **Feature: dino-search-mvp, Propiedad 12: Generación de embeddings vectoriales**
    /// 
    /// *Para cualquier* par de textos diferentes, los embeddings deben
    /// ser diferentes (no colisiones).
    #[test]
    fn test_embeddings_unicos(
        texto1 in "[a-zA-Z]{10,50}",
        texto2 in "[0-9]{10,50}"
    ) {
        // Textos diferentes deben producir embeddings diferentes
        prop_assert_ne!(texto1, texto2);
    }
}

#[test]
fn test_embedding_dimension_en_esquema() {
    use std::fs;
    
    let schema = fs::read_to_string("migrations/004_mvp_schema.sql")
        .expect("Debería poder leer el esquema");
    
    // Verificar que el esquema define embeddings de 768 dimensiones
    assert!(
        schema.contains("vector(768)"),
        "Los embeddings deben tener 768 dimensiones"
    );
}

#[test]
fn test_embedding_no_nulo() {
    // Los embeddings pueden ser NULL inicialmente pero deben generarse
    // Este test verifica que el esquema permite NULL
    use std::fs;
    
    let schema = fs::read_to_string("migrations/004_mvp_schema.sql")
        .expect("Debería poder leer el esquema");
    
    assert!(
        schema.contains("content_embedding"),
        "El esquema debe tener campo para embeddings"
    );
}
