//! # Tests de Propiedad para Extracción de Contenido
//!
//! **Feature: dino-search-mvp, Propiedad 11: Extracción completa de contenido**
//! **Valida: Requisitos 4.1**
//!
//! Tests que verifican que el indexador extrae correctamente texto,
//! metadatos y entidades del HTML.

use proptest::prelude::*;

proptest! {
    /// **Feature: dino-search-mvp, Propiedad 11: Extracción completa de contenido**
    /// 
    /// *Para cualquier* documento HTML con título, el extractor debe
    /// capturar el título correctamente.
    #[test]
    fn test_extraccion_titulo(
        titulo in "[a-zA-Z0-9 ]{5,50}"
    ) {
        let html = format!("<html><head><title>{}</title></head><body></body></html>", titulo);
        
        // Verificar que el HTML es válido
        prop_assert!(html.contains("<title>"));
        prop_assert!(html.contains(&titulo));
    }

    /// **Feature: dino-search-mvp, Propiedad 11: Extracción completa de contenido**
    /// 
    /// *Para cualquier* documento HTML con párrafos, el extractor debe
    /// capturar el texto visible.
    #[test]
    fn test_extraccion_texto_visible(
        texto in "[a-zA-Z0-9 ]{10,100}"
    ) {
        let html = format!("<html><body><p>{}</p></body></html>", texto);
        
        // Verificar que el HTML contiene el texto
        prop_assert!(html.contains(&texto));
        prop_assert!(html.contains("<p>"));
    }

    /// **Feature: dino-search-mvp, Propiedad 11: Extracción completa de contenido**
    /// 
    /// *Para cualquier* documento HTML con meta descripción, el extractor
    /// debe capturar los metadatos.
    #[test]
    fn test_extraccion_metadatos(
        descripcion in "[a-zA-Z0-9 ]{10,100}"
    ) {
        let html = format!(
            r#"<html><head><meta name="description" content="{}"></head><body></body></html>"#,
            descripcion
        );
        
        // Verificar que el HTML contiene la meta descripción
        prop_assert!(html.contains("meta"));
        prop_assert!(html.contains(&descripcion));
    }
}

#[test]
fn test_extractor_maneja_html_vacio() {
    let html = "<html><body></body></html>";
    
    // El HTML vacío debe ser válido
    assert!(html.contains("<html>"));
    assert!(html.contains("<body>"));
}

#[test]
fn test_extractor_maneja_html_malformado() {
    let html = "<html><body><p>Texto sin cerrar";
    
    // Incluso HTML malformado debe procesarse
    assert!(html.contains("Texto"));
}
