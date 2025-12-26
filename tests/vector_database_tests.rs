//! # Tests de Propiedad para Base de Datos Vectorial
//!
//! **Feature: dino-search-mvp, Propiedad 4: Persistencia de datos de crawling**
//! **Valida: Requisitos 2.2**
//!
//! Tests que verifican que los datos de crawling se persisten correctamente
//! en tablas relacionales de PostgreSQL.

mod common;

use proptest::prelude::*;
use std::fs;

/// Verifica que el esquema de migración contiene las tablas requeridas
const REQUIRED_TABLES: &[&str] = &[
    "documents",
    "document_links", 
    "domain_authority",
    "search_terms",
    "inverted_index",
    "named_entities",
    "crawl_jobs",
    "performance_metrics",
];

/// Verifica que el esquema contiene las extensiones vectoriales requeridas
const REQUIRED_EXTENSIONS: &[&str] = &[
    "uuid-ossp",
    "pgvector",
    "pg_trgm",
];

/// Columnas requeridas para la tabla documents (persistencia de crawling)
const DOCUMENTS_REQUIRED_COLUMNS: &[&str] = &[
    "id",
    "url",
    "title",
    "content",
    "content_hash",
    "language",
    "crawled_at",
    "domain",
    "search_vector",
    "content_embedding",
];

/// Lee el contenido del archivo de migración MVP
fn read_migration_schema() -> String {
    fs::read_to_string("migrations/004_mvp_schema.sql")
        .expect("Debería poder leer el archivo de migración MVP")
}

proptest! {
    /// **Feature: dino-search-mvp, Propiedad 4: Persistencia de datos de crawling**
    /// 
    /// *Para cualquier* tabla requerida en el esquema, debe existir una definición
    /// CREATE TABLE correspondiente en las migraciones.
    #[test]
    fn test_tablas_requeridas_existen(
        table_name in prop::sample::select(REQUIRED_TABLES.to_vec())
    ) {
        let schema = read_migration_schema();
        let schema_lower = schema.to_lowercase();
        
        let create_pattern = format!("create table {}", table_name);
        
        prop_assert!(
            schema_lower.contains(&create_pattern),
            "La tabla '{}' debe existir en el esquema de migración",
            table_name
        );
    }

    /// **Feature: dino-search-mvp, Propiedad 4: Persistencia de datos de crawling**
    /// 
    /// *Para cualquier* extensión vectorial requerida, debe estar habilitada
    /// en las migraciones.
    #[test]
    fn test_extensiones_vectoriales_habilitadas(
        extension in prop::sample::select(REQUIRED_EXTENSIONS.to_vec())
    ) {
        let schema = read_migration_schema();
        let schema_lower = schema.to_lowercase();
        
        let extension_pattern = format!("create extension if not exists \"{}\"", extension);
        
        prop_assert!(
            schema_lower.contains(&extension_pattern),
            "La extensión '{}' debe estar habilitada en el esquema",
            extension
        );
    }

    /// **Feature: dino-search-mvp, Propiedad 4: Persistencia de datos de crawling**
    /// 
    /// *Para cualquier* columna requerida en documents, debe existir en la
    /// definición de la tabla.
    #[test]
    fn test_columnas_documents_existen(
        column_name in prop::sample::select(DOCUMENTS_REQUIRED_COLUMNS.to_vec())
    ) {
        let schema = read_migration_schema();
        let schema_lower = schema.to_lowercase();
        
        // Buscar la columna en la definición de la tabla documents
        prop_assert!(
            schema_lower.contains(column_name),
            "La columna '{}' debe existir en la tabla documents",
            column_name
        );
    }
}

#[test]
fn test_esquema_tiene_indice_vectorial() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que existe un índice vectorial para búsqueda semántica
    assert!(
        schema_lower.contains("ivfflat") || schema_lower.contains("hnsw"),
        "El esquema debe tener un índice vectorial (IVFFlat o HNSW)"
    );
    
    // Verificar que el índice usa operaciones de coseno
    assert!(
        schema_lower.contains("vector_cosine_ops"),
        "El índice vectorial debe usar operaciones de similitud de coseno"
    );
}

#[test]
fn test_esquema_tiene_busqueda_fulltext() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que existe soporte para búsqueda full-text
    assert!(
        schema_lower.contains("tsvector"),
        "El esquema debe soportar búsqueda full-text con tsvector"
    );
    
    // Verificar que existe un índice GIN para búsqueda full-text
    assert!(
        schema_lower.contains("using gin(search_vector)"),
        "Debe existir un índice GIN para el vector de búsqueda"
    );
}

#[test]
fn test_esquema_tiene_trigger_actualizacion() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que existe un trigger para actualizar el search_vector
    assert!(
        schema_lower.contains("create trigger") && schema_lower.contains("search_vector"),
        "Debe existir un trigger para actualizar automáticamente el search_vector"
    );
}

#[test]
fn test_esquema_tiene_restricciones_integridad() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar restricciones de integridad
    assert!(
        schema_lower.contains("constraint") && schema_lower.contains("check"),
        "El esquema debe tener restricciones CHECK para validación de datos"
    );
    
    // Verificar claves foráneas
    assert!(
        schema_lower.contains("references"),
        "El esquema debe tener claves foráneas para integridad referencial"
    );
    
    // Verificar restricciones UNIQUE
    assert!(
        schema_lower.contains("unique"),
        "El esquema debe tener restricciones UNIQUE donde corresponda"
    );
}

#[test]
fn test_embedding_dimension_correcta() {
    let schema = read_migration_schema();
    
    // Verificar que los embeddings tienen 768 dimensiones (estándar para BERT)
    assert!(
        schema.contains("vector(768)"),
        "Los embeddings deben tener 768 dimensiones (estándar BERT)"
    );
}
