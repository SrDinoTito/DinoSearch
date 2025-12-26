//! # Utilidades Comunes de Testing
//!
//! Utilidades compartidas para todos los tests del proyecto.

use std::fs;
use std::path::{Path, PathBuf};

/// Lista de términos inapropiados que no deben aparecer en archivos de datos
pub const INAPPROPRIATE_TERMS: &[&str] = &[
    "pene", "penis", "dick", "cock", "fuck", "shit", "damn", "hell",
    "bitch", "ass", "bastard", "crap", "piss", "tits", "boobs"
];

/// Patrones que indican manejo silencioso de errores (malas prácticas)
pub const SILENT_ERROR_PATTERNS: &[&str] = &[
    "Err(_) => continue",
    "Err(_) => {}",
    "Err(_) => ()",
    "Err(_) => return",
    ".unwrap_or_default()",
    ".unwrap_or(())",
    "let _ = ",
    "_ = ",
];

/// Encuentra archivos de datos con una extensión específica
/// 
/// # Parámetros
/// - `extension`: Extensión del archivo a buscar (sin punto)
/// 
/// # Retorna
/// Vector de rutas a los archivos encontrados
pub fn find_data_files_with_extension(extension: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let data_dirs = vec!["data", "fixtures", "test_data", "config"];
    
    for dir in data_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(file_ext) = path.extension() {
                        if file_ext == extension {
                            files.push(path);
                        }
                    }
                }
            }
        }
    }
    files
}

/// Obtiene todos los archivos .rs en el directorio src
/// 
/// # Retorna
/// Vector de rutas a todos los archivos Rust del proyecto
pub fn get_rust_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    
    // Archivos en src/
    if let Ok(entries) = fs::read_dir("src") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().map_or(false, |ext| ext == "rs") {
                files.push(path);
            }
        }
    }
    
    // Archivos en subdirectorios
    let subdirs = vec![
        "src/spider", 
        "src/parser", 
        "src/request", 
        "src/utils", 
        "src/config", 
        "src/database"
    ];
    
    for subdir in subdirs {
        if let Ok(entries) = fs::read_dir(subdir) {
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

/// Verifica si un error silencioso es aceptable en contexto específico
/// 
/// # Parámetros
/// - `line`: Línea de código a verificar
/// 
/// # Retorna
/// `true` si el error silencioso es aceptable en ese contexto
pub fn is_acceptable_silent_error(line: &str) -> bool {
    line.contains("// Error aceptable") ||
    line.contains("// OK ignorar") ||
    line.contains("test") ||
    line.contains("debug") ||
    line.contains("#[test]") ||
    line.contains("#[cfg(test)]")
}

/// Verifica si una configuración hardcodeada es aceptable
/// 
/// # Parámetros
/// - `line`: Línea de código a verificar
/// - `file_path`: Ruta del archivo donde se encuentra la línea
/// 
/// # Retorna
/// `true` si la configuración hardcodeada es aceptable en ese contexto
pub fn is_acceptable_hardcoded_config(line: &str, file_path: &Path) -> bool {
    // Permitir en archivos de test
    if file_path.to_string_lossy().contains("test") || 
       line.contains("#[test]") ||
       line.contains("#[cfg(test)]") {
        return true;
    }
    
    // Permitir en ejemplos/documentación
    if line.contains("example") || line.contains("Example") || line.contains("ejemplo") {
        return true;
    }
    
    // Permitir en comentarios
    if line.trim_start().starts_with("//") {
        return true;
    }
    
    // Permitir en mensajes de error y logging
    if line.contains("tracing::") || line.contains("println!") || line.contains("format!") {
        return true;
    }
    
    // Permitir en funciones de valores por defecto
    if line.contains("fn default_") || line.contains("unwrap_or") {
        return true;
    }
    
    // Permitir en construcción de URL de conexión (usa valores de config)
    if line.contains("format!") && line.contains("postgresql://") {
        return true;
    }
    
    false
}
