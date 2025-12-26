//! # Tests de Consistencia en Manejo de Errores
//!
//! **Feature: dino-search-improvements, Propiedad 2: Consistencia en manejo de errores**
//! **Valida: Requisitos 2.3**
//!
//! Tests que verifican que todos los patrones de manejo de errores
//! registran o manejan errores apropiadamente, sin silenciarlos.

mod common;

use proptest::prelude::*;
use std::fs;
use std::path::Path;
use common::{SILENT_ERROR_PATTERNS, get_rust_files, is_acceptable_silent_error};

proptest! {
    #[test]
    fn test_archivos_rust_manejan_errores_correctamente(
        file_name in prop::sample::select(get_rust_files())
    ) {
        if let Ok(content) = fs::read_to_string(&file_name) {
            let lines: Vec<&str> = content.lines().collect();
            
            for (line_num, line) in lines.iter().enumerate() {
                let line_trimmed = line.trim();
                
                // Saltar comentarios y líneas vacías
                if line_trimmed.starts_with("//") || line_trimmed.is_empty() {
                    continue;
                }
                
                // Verificar patrones de error silencioso
                for &pattern in SILENT_ERROR_PATTERNS {
                    if line_trimmed.contains(pattern) {
                        if is_acceptable_silent_error(line_trimmed) {
                            continue;
                        }
                        
                        prop_assert!(
                            false,
                            "Archivo {} línea {}: Patrón de error silencioso '{}' en: {}",
                            file_name.display(),
                            line_num + 1,
                            pattern,
                            line_trimmed
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn test_tipos_error_definidos_correctamente() {
    let error_file = Path::new("src/error.rs");
    
    if error_file.exists() {
        let content = fs::read_to_string(error_file)
            .expect("Debería poder leer error.rs");
        
        assert!(
            content.contains("enum DinoSearchError") || content.contains("struct DinoSearchError"),
            "error.rs debe definir el tipo DinoSearchError"
        );
        
        assert!(
            content.contains("impl fmt::Display"),
            "DinoSearchError debe implementar el trait Display"
        );
        
        assert!(
            content.contains("impl std::error::Error"),
            "DinoSearchError debe implementar el trait std::error::Error"
        );
        
        assert!(
            content.contains("type Result<T>") || content.contains("pub type Result<T>"),
            "Debe definir el alias de tipo Result<T>"
        );
    }
}

#[test]
fn test_funcion_main_retorna_result() {
    let main_file = Path::new("src/main.rs");
    
    if main_file.exists() {
        let content = fs::read_to_string(main_file)
            .expect("Debería poder leer main.rs");
        
        assert!(
            content.contains("async fn main() -> Result<()>") || 
            content.contains("fn main() -> Result<()>"),
            "La función main debe retornar Result<()>"
        );
    }
}
