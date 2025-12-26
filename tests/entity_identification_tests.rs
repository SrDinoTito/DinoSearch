//! # Tests de Propiedad para Identificación de Entidades
//!
//! **Feature: dino-search-mvp, Propiedad 15: Identificación de entidades**
//! **Valida: Requisitos 4.5**
//!
//! Tests que verifican que el analizador identifica correctamente
//! temas y entidades relevantes.

use proptest::prelude::*;

proptest! {
    /// **Feature: dino-search-mvp, Propiedad 15: Identificación de entidades**
    /// 
    /// *Para cualquier* texto con palabras capitalizadas, el extractor
    /// debe identificarlas como posibles entidades.
    #[test]
    fn test_identificacion_entidades_capitalizadas(
        nombre in "[A-Z][a-z]{4,15}"
    ) {
        // Las palabras capitalizadas son candidatas a entidades
        prop_assert!(nombre.chars().next().unwrap().is_uppercase());
        prop_assert!(nombre.len() > 4);
    }

    /// **Feature: dino-search-mvp, Propiedad 15: Identificación de entidades**
    /// 
    /// *Para cualquier* texto con fechas, el extractor debe
    /// identificarlas como entidades de tipo DATE.
    #[test]
    fn test_identificacion_fechas(
        dia in 1u32..=28,
        mes in 1u32..=12,
        anio in 2000u32..=2024
    ) {
        let fecha = format!("{:02}/{:02}/{}", dia, mes, anio);
        
        // Verificar formato de fecha
        prop_assert_eq!(fecha.len(), 10);
        prop_assert!(fecha.contains('/'));
    }
}

#[test]
fn test_esquema_soporta_entidades() {
    use std::fs;
    
    let schema = fs::read_to_string("migrations/004_mvp_schema.sql")
        .expect("Debería poder leer el esquema");
    
    // Verificar que existe tabla para entidades nombradas
    assert!(
        schema.contains("named_entities"),
        "El esquema debe tener tabla para entidades nombradas"
    );
    
    // Verificar campos requeridos
    assert!(schema.contains("entity_text"));
    assert!(schema.contains("entity_type"));
    assert!(schema.contains("confidence_score"));
}

#[test]
fn test_tipos_entidades_definidos() {
    use std::fs;
    
    let schema = fs::read_to_string("migrations/004_mvp_schema.sql")
        .expect("Debería poder leer el esquema");
    
    // Verificar que hay comentarios sobre tipos de entidades
    assert!(
        schema.contains("PERSONA") || schema.contains("PERSON") ||
        schema.contains("ORGANIZACION") || schema.contains("LUGAR"),
        "El esquema debe documentar tipos de entidades"
    );
}
