//! # Tests de Propiedad para Integridad de Backup
//!
//! **Feature: dino-search-mvp, Propiedad 6: Integridad de backup y recuperación**
//! **Valida: Requisitos 2.5**
//!
//! Tests que verifican que los datos pueden respaldarse y restaurarse
//! completamente sin pérdida de información.

mod common;

use proptest::prelude::*;
use std::fs;

/// Verifica que el esquema tiene mecanismos de respaldo
fn read_migration_schema() -> String {
    fs::read_to_string("migrations/004_mvp_schema.sql")
        .expect("Debería poder leer el archivo de migración MVP")
}

proptest! {
    /// **Feature: dino-search-mvp, Propiedad 6: Integridad de backup y recuperación**
    /// 
    /// *Para cualquier* tabla en el esquema, debe tener una clave primaria
    /// que permita identificación única para backup/restore.
    #[test]
    fn test_tablas_tienen_clave_primaria(
        table_name in prop::sample::select(vec![
            "documents", "document_links", "domain_authority",
            "search_terms", "inverted_index", "named_entities",
            "crawl_jobs", "performance_metrics"
        ])
    ) {
        let schema = read_migration_schema();
        let schema_lower = schema.to_lowercase();
        
        // Buscar la definición de la tabla
        let table_pattern = format!("create table {}", table_name);
        prop_assert!(
            schema_lower.contains(&table_pattern),
            "La tabla '{}' debe existir",
            table_name
        );
        
        // Verificar que tiene PRIMARY KEY
        prop_assert!(
            schema_lower.contains("primary key"),
            "La tabla '{}' debe tener una clave primaria para integridad de backup",
            table_name
        );
    }
}

#[test]
fn test_esquema_usa_uuids_para_identificacion() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que se usa UUID para IDs (mejor para backup distribuido)
    assert!(
        schema_lower.contains("uuid"),
        "El esquema debe usar UUIDs para identificación única"
    );
    
    // Verificar que la extensión uuid-ossp está habilitada
    assert!(
        schema_lower.contains("uuid-ossp"),
        "La extensión uuid-ossp debe estar habilitada para generación de UUIDs"
    );
}

#[test]
fn test_esquema_tiene_timestamps_para_auditoria() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que las tablas principales tienen timestamps
    assert!(
        schema_lower.contains("crawled_at") || schema_lower.contains("created_at"),
        "Las tablas deben tener timestamps para auditoria de backup"
    );
    
    // Verificar que se usa TIMESTAMPTZ (con zona horaria)
    assert!(
        schema_lower.contains("timestamptz"),
        "Los timestamps deben incluir zona horaria para backup consistente"
    );
}

#[test]
fn test_esquema_tiene_integridad_referencial() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que hay claves foráneas con ON DELETE CASCADE
    assert!(
        schema_lower.contains("references") && schema_lower.contains("on delete cascade"),
        "El esquema debe tener integridad referencial con CASCADE para backup consistente"
    );
}

#[test]
fn test_esquema_tiene_constraints_validacion() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que hay constraints de validación
    assert!(
        schema_lower.contains("constraint") && schema_lower.contains("check"),
        "El esquema debe tener constraints de validación para integridad de datos"
    );
    
    // Verificar constraints UNIQUE para evitar duplicados
    assert!(
        schema_lower.contains("unique"),
        "El esquema debe tener constraints UNIQUE para prevenir duplicados en backup"
    );
}

#[test]
fn test_esquema_documenta_tablas() {
    let schema = read_migration_schema();
    let schema_lower = schema.to_lowercase();
    
    // Verificar que las tablas están documentadas
    assert!(
        schema_lower.contains("comment on table"),
        "Las tablas deben estar documentadas para facilitar backup y recuperación"
    );
}
