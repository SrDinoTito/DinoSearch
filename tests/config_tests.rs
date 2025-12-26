//! # Tests de Externalización de Configuración
//!
//! **Feature: dino-search-improvements, Propiedad 3: Externalización de configuración**
//! **Valida: Requisitos 2.4**
//!
//! Tests que verifican que todos los valores de configuración
//! se cargan desde fuentes externas, no hardcodeados.

mod common;

use proptest::prelude::*;
use std::fs;
use std::path::Path;
use common::{get_rust_files, is_acceptable_hardcoded_config};

/// Patrones que indican configuración hardcodeada (malas prácticas)
const HARDCODED_PATTERNS: &[&str] = &[
    "\"https://",
    "\"http://",
    "\"localhost\"",
    "\"127.0.0.1\"",
    ":5432",
    ":8080",
    ":3000",
    "\"postgres\"",
    "\"mysql\"",
    "\"redis\"",
];

fn get_rust_source_files() -> Vec<std::path::PathBuf> {
    get_rust_files()
}

proptest! {
    #[test]
    fn test_archivos_rust_usan_configuracion_externa(
        file_name in prop::sample::select(get_rust_source_files())
    ) {
        if let Ok(content) = fs::read_to_string(&file_name) {
            let lines: Vec<&str> = content.lines().collect();
            
            for (line_num, line) in lines.iter().enumerate() {
                let line_trimmed = line.trim();
                
                // Saltar comentarios, vacíos, tests y ejemplos
                if line_trimmed.starts_with("//") || 
                   line_trimmed.is_empty() ||
                   line_trimmed.contains("#[test]") ||
                   line_trimmed.contains("example") ||
                   line_trimmed.contains("ejemplo") {
                    continue;
                }
                
                // Verificar si estamos en un módulo de test
                let mut in_test_module = false;
                for i in 0..line_num {
                    if lines[i].contains("#[cfg(test)]") {
                        in_test_module = true;
                        break;
                    }
                }
                
                if in_test_module {
                    continue;
                }
                
                // Verificar patrones hardcodeados
                for &pattern in HARDCODED_PATTERNS {
                    if line_trimmed.contains(pattern) {
                        if is_acceptable_hardcoded_config(line_trimmed, &file_name) {
                            continue;
                        }
                        
                        prop_assert!(
                            false,
                            "Archivo {} línea {}: Config hardcodeada '{}' en: {}",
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
fn test_funcion_main_usa_configuracion() {
    let main_file = Path::new("src/main.rs");
    
    if main_file.exists() {
        let content = fs::read_to_string(main_file)
            .expect("Debería poder leer main.rs");
        
        assert!(
            content.contains("Config::from_env()") || 
            content.contains("config::") ||
            content.contains("Config::"),
            "main.rs debe cargar configuración desde fuentes externas"
        );
    }
}

#[test]
fn test_archivo_env_example_existe() {
    let env_example = Path::new(".env.example");
    
    assert!(
        env_example.exists(),
        "El archivo .env.example debe existir"
    );
    
    if env_example.exists() {
        let content = fs::read_to_string(env_example)
            .expect("Debería poder leer .env.example");
        
        assert!(
            content.contains("DINO_DB_"),
            ".env.example debe contener variables de configuración de base de datos"
        );
    }
}
