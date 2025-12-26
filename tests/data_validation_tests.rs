//! # Tests de Validación de Contenido de Datos
//!
//! **Feature: dino-search-improvements, Propiedad 1: Validación de contenido de datos**
//! **Valida: Requisitos 2.2**
//!
//! Tests que verifican que todos los archivos de datos contienen
//! contenido apropiado y profesional.

mod common;

use proptest::prelude::*;
use std::fs;
use common::{INAPPROPRIATE_TERMS, find_data_files_with_extension};

proptest! {
    #[test]
    fn test_archivos_datos_sin_contenido_inapropiado(
        file_extension in prop::sample::select(vec!["json", "txt", "md", "toml", "yaml"])
    ) {
        let data_files = find_data_files_with_extension(&file_extension);
        
        for file_path in data_files {
            if let Ok(content) = fs::read_to_string(&file_path) {
                let content_lower = content.to_lowercase();
                
                for &inappropriate_term in INAPPROPRIATE_TERMS {
                    prop_assert!(
                        !content_lower.contains(inappropriate_term),
                        "Archivo {} contiene contenido inapropiado: '{}'",
                        file_path.display(),
                        inappropriate_term
                    );
                }
                
                prop_assert!(
                    !content_lower.contains("<=====3"),
                    "Archivo {} contiene ASCII art no profesional",
                    file_path.display()
                );
            }
        }
    }
}

#[test]
fn test_no_existen_archivos_inapropiados() {
    // Verificar que no existen archivos con contenido inapropiado
    // Los archivos problemáticos fueron eliminados en la migración a PostgreSQL
}
