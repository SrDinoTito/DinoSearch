//! # Tests de Configuración de Conexión a Base de Datos
//!
//! **Feature: dino-search-improvements, Propiedad 4: Configuración de conexión a BD**
//! **Valida: Requisitos 3.4**
//!
//! Tests que verifican que todas las conexiones de base de datos
//! usan variables de entorno para parámetros de conexión.

mod common;

use proptest::prelude::*;
use std::fs;
use std::path::Path;
use common::is_acceptable_hardcoded_config;

/// Patrones que indican configuración de BD hardcodeada
const HARDCODED_DB_PATTERNS: &[&str] = &[
    "postgresql://",
    "postgres://",
    "host=localhost",
    "port=5432",
    "dbname=",
    "user=postgres",
    "password=",
];

/// Obtiene archivos relacionados con base de datos
fn get_database_related_files() -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let db_dirs = vec!["src/database", "src/config"];
    
    for dir in db_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && path.extension().map_or(false, |ext| ext == "rs") {
                    files.push(path);
                }
            }
        }
    }
    files
}

proptest! {
    #[test]
    fn test_archivos_bd_usan_variables_entorno(
        file_name in prop::sample::select(get_database_related_files())
    ) {
        if let Ok(content) = fs::read_to_string(&file_name) {
            let lines: Vec<&str> = content.lines().collect();
            
            for (line_num, line) in lines.iter().enumerate() {
                let line_trimmed = line.trim();
                
                // Saltar comentarios, vacíos y tests
                if line_trimmed.starts_with("//") || 
                   line_trimmed.is_empty() ||
                   line_trimmed.contains("#[test]") {
                    continue;
                }
                
                // Verificar si estamos en módulo de test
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
                
                // Verificar patrones de BD hardcodeados
                for &pattern in HARDCODED_DB_PATTERNS {
                    if line_trimmed.contains(pattern) {
                        if is_acceptable_hardcoded_db_config(line_trimmed, &file_name) {
                            continue;
                        }
                        
                        prop_assert!(
                            false,
                            "Archivo {} línea {}: Config BD hardcodeada '{}' en: {}",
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

/// Verifica si una configuración de BD hardcodeada es aceptable
fn is_acceptable_hardcoded_db_config(line: &str, file_path: &Path) -> bool {
    is_acceptable_hardcoded_config(line, file_path) ||
    // Permitir format! que usa variables de configuración
    (line.contains("format!") && (
        line.contains("self.") ||
        line.contains("{}") ||  // Usa placeholders, no valores hardcodeados
        line.contains("&self.host") ||
        line.contains("&self.port")
    )) ||
    // Permitir construcción de URL con placeholders
    line.contains("postgresql://{}") ||
    line.contains("postgres://{}") ||
    // Permitir en documentación
    line.contains("///") ||
    line.contains("//!")
}

#[test]
fn test_config_bd_usa_variables_entorno() {
    let config_file = Path::new("src/config/settings.rs");
    
    if config_file.exists() {
        let content = fs::read_to_string(config_file)
            .expect("Debería poder leer archivo de configuración");
        
        assert!(
            content.contains("DINO_DB_HOST") || content.contains("env::var"),
            "La configuración de BD debe usar variables de entorno"
        );
    }
}
