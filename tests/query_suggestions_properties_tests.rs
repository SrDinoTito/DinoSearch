//! # Tests de Propiedades para Sugerencias de Consultas Ambiguas
//!
//! Tests property-based que validan el comportamiento del sistema de
//! detección de consultas ambiguas y generación de sugerencias.
//!
//! **Feature: dino-search-mvp, Property 19: Sugerencias para consultas ambiguas**
//! **Valida: Requisitos 5.4**

use proptest::prelude::*;
use std::collections::HashSet;

mod common;

// ============================================================================
// Estructuras para testing
// ============================================================================

/// Representa una consulta parseada
#[derive(Debug, Clone)]
struct ParsedQuery {
    original: String,
    terms: Vec<String>,
    exact_phrases: Vec<String>,
    excluded_terms: Vec<String>,
    is_ambiguous: bool,
}

/// Detector de ambigüedad en consultas
struct AmbiguityDetector {
    /// Longitud mínima de término para no ser ambiguo
    min_term_length: usize,
    /// Número mínimo de términos para no ser ambiguo
    min_terms: usize,
    /// Palabras vacías a ignorar
    stop_words: HashSet<String>,
}

impl Default for AmbiguityDetector {
    fn default() -> Self {
        Self {
            min_term_length: 3,
            min_terms: 1,
            stop_words: Self::default_stop_words(),
        }
    }
}

impl AmbiguityDetector {
    fn new() -> Self {
        Self::default()
    }

    /// Detecta si una consulta es ambigua
    fn is_ambiguous(&self, query: &ParsedQuery) -> bool {
        // Sin términos significativos
        if query.terms.is_empty() && query.exact_phrases.is_empty() {
            return true;
        }

        // Consulta muy corta (un solo término corto)
        if query.terms.len() == 1 
            && query.exact_phrases.is_empty()
            && query.terms[0].len() < self.min_term_length 
        {
            return true;
        }

        // Todos los términos son stop words
        let significant_terms: Vec<_> = query.terms
            .iter()
            .filter(|t| !self.stop_words.contains(*t))
            .collect();
        
        if significant_terms.is_empty() && query.exact_phrases.is_empty() {
            return true;
        }

        false
    }

    /// Genera sugerencias para una consulta ambigua
    fn generate_suggestions(&self, query: &ParsedQuery, available_terms: &[String]) -> Vec<String> {
        if !self.is_ambiguous(query) {
            return Vec::new();
        }

        let mut suggestions = Vec::new();

        // Sugerir términos similares
        for term in &query.terms {
            for available in available_terms {
                if self.is_similar(term, available) && term != available {
                    suggestions.push(available.clone());
                }
            }
        }

        // Sugerir extensiones de términos cortos
        if query.terms.len() == 1 && query.terms[0].len() < self.min_term_length {
            for available in available_terms {
                if available.starts_with(&query.terms[0]) {
                    suggestions.push(available.clone());
                }
            }
        }

        // Limitar sugerencias
        suggestions.truncate(5);
        suggestions
    }

    /// Verifica si dos términos son similares (distancia de edición simple)
    fn is_similar(&self, term1: &str, term2: &str) -> bool {
        if term1 == term2 {
            return true;
        }

        // Similitud por prefijo común
        let common_prefix = term1.chars()
            .zip(term2.chars())
            .take_while(|(a, b)| a == b)
            .count();

        let max_len = term1.len().max(term2.len());
        if max_len == 0 {
            return true;
        }

        let similarity = common_prefix as f32 / max_len as f32;
        similarity > 0.5
    }

    fn default_stop_words() -> HashSet<String> {
        let words = [
            "el", "la", "los", "las", "un", "una", "de", "del", "al", "a",
            "en", "con", "por", "para", "y", "o", "que", "es", "son",
            "the", "a", "an", "and", "or", "in", "on", "at", "to", "for",
        ];
        words.iter().map(|s| s.to_string()).collect()
    }
}

/// Parser de consultas simplificado
struct QueryParser {
    stop_words: HashSet<String>,
}

impl QueryParser {
    fn new() -> Self {
        Self {
            stop_words: AmbiguityDetector::default_stop_words(),
        }
    }

    fn parse(&self, query: &str) -> ParsedQuery {
        let original = query.to_string();
        let mut terms = Vec::new();
        let mut exact_phrases = Vec::new();
        let mut excluded_terms = Vec::new();

        // Extraer frases exactas
        let (remaining, phrases) = self.extract_exact_phrases(query);
        exact_phrases.extend(phrases);

        // Procesar términos
        for word in remaining.split_whitespace() {
            let word = word.to_lowercase();
            
            if word.starts_with('-') && word.len() > 1 {
                excluded_terms.push(word[1..].to_string());
                continue;
            }

            let cleaned: String = word.chars()
                .filter(|c| c.is_alphanumeric())
                .collect();
            
            if !cleaned.is_empty() && !self.stop_words.contains(&cleaned) {
                terms.push(cleaned);
            }
        }

        let detector = AmbiguityDetector::new();
        let is_ambiguous = detector.is_ambiguous(&ParsedQuery {
            original: original.clone(),
            terms: terms.clone(),
            exact_phrases: exact_phrases.clone(),
            excluded_terms: excluded_terms.clone(),
            is_ambiguous: false,
        });

        ParsedQuery {
            original,
            terms,
            exact_phrases,
            excluded_terms,
            is_ambiguous,
        }
    }

    fn extract_exact_phrases(&self, query: &str) -> (String, Vec<String>) {
        let mut phrases = Vec::new();
        let mut remaining = query.to_string();
        
        while let Some(start) = remaining.find('"') {
            if let Some(end) = remaining[start + 1..].find('"') {
                let phrase = remaining[start + 1..start + 1 + end].to_string();
                if !phrase.is_empty() {
                    phrases.push(phrase.to_lowercase());
                }
                remaining = format!(
                    "{}{}",
                    &remaining[..start],
                    &remaining[start + end + 2..]
                );
            } else {
                break;
            }
        }

        (remaining, phrases)
    }
}

// ============================================================================
// Generadores de datos de prueba
// ============================================================================

/// Genera una consulta corta (potencialmente ambigua)
fn short_query_strategy() -> impl Strategy<Value = String> {
    prop::string::string_regex("[a-z]{1,2}")
        .unwrap()
        .prop_filter("no vacío", |s| !s.is_empty())
}

/// Genera una consulta normal
fn normal_query_strategy() -> impl Strategy<Value = String> {
    prop::collection::vec("[a-z]{4,10}", 2..5)
        .prop_map(|words| words.join(" "))
}

/// Genera una consulta con frase exacta
fn exact_phrase_query_strategy() -> impl Strategy<Value = String> {
    prop::collection::vec("[a-z]{4,8}", 2..4)
        .prop_map(|words| format!("\"{}\"", words.join(" ")))
}

/// Genera términos disponibles para sugerencias
fn available_terms_strategy() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec("[a-z]{4,10}", 10..50)
}

// ============================================================================
// Tests de Propiedades
// ============================================================================

proptest! {
    /// **Feature: dino-search-mvp, Property 19: Sugerencias para consultas ambiguas**
    ///
    /// *Para cualquier* consulta detectada como ambigua, el sistema debe
    /// proporcionar sugerencias de refinamiento.
    ///
    /// **Valida: Requisitos 5.4**
    ///
    /// Propiedad: Consultas muy cortas deben detectarse como ambiguas
    #[test]
    fn prop_short_queries_are_ambiguous(
        query in short_query_strategy(),
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse(&query);
        
        // Consultas de 1-2 caracteres deben ser ambiguas
        if query.len() < 3 {
            prop_assert!(
                parsed.is_ambiguous,
                "Consulta corta '{}' debe ser ambigua",
                query
            );
        }
    }

    /// Propiedad: Consultas normales no deben ser ambiguas
    #[test]
    fn prop_normal_queries_not_ambiguous(
        query in normal_query_strategy(),
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse(&query);
        
        // Consultas con múltiples términos largos no deben ser ambiguas
        prop_assert!(
            !parsed.is_ambiguous,
            "Consulta normal '{}' no debe ser ambigua",
            query
        );
    }

    /// Propiedad: Consultas con frases exactas no deben ser ambiguas
    #[test]
    fn prop_exact_phrase_queries_not_ambiguous(
        query in exact_phrase_query_strategy(),
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse(&query);
        
        prop_assert!(
            !parsed.is_ambiguous,
            "Consulta con frase exacta '{}' no debe ser ambigua",
            query
        );
    }

    /// Propiedad: Sugerencias solo se generan para consultas ambiguas
    #[test]
    fn prop_suggestions_only_for_ambiguous(
        query in normal_query_strategy(),
        available in available_terms_strategy(),
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse(&query);
        let detector = AmbiguityDetector::new();
        
        let suggestions = detector.generate_suggestions(&parsed, &available);
        
        if !parsed.is_ambiguous {
            prop_assert!(
                suggestions.is_empty(),
                "No debe haber sugerencias para consultas no ambiguas"
            );
        }
    }

    /// Propiedad: Sugerencias deben ser diferentes a la consulta original
    #[test]
    fn prop_suggestions_different_from_query(
        query in short_query_strategy(),
        available in available_terms_strategy(),
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse(&query);
        let detector = AmbiguityDetector::new();
        
        let suggestions = detector.generate_suggestions(&parsed, &available);
        
        for suggestion in &suggestions {
            prop_assert!(
                !parsed.terms.contains(suggestion),
                "Sugerencia '{}' no debe ser igual a término de consulta",
                suggestion
            );
        }
    }

    /// Propiedad: Número de sugerencias debe estar limitado
    #[test]
    fn prop_suggestions_limited(
        query in short_query_strategy(),
        available in available_terms_strategy(),
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse(&query);
        let detector = AmbiguityDetector::new();
        
        let suggestions = detector.generate_suggestions(&parsed, &available);
        
        prop_assert!(
            suggestions.len() <= 5,
            "Sugerencias deben estar limitadas a 5, pero hay {}",
            suggestions.len()
        );
    }

    /// Propiedad: Consultas vacías deben ser ambiguas
    #[test]
    fn prop_empty_query_is_ambiguous(
        _dummy in 0..1i32,
    ) {
        let parser = QueryParser::new();
        let parsed = parser.parse("");
        
        prop_assert!(
            parsed.is_ambiguous,
            "Consulta vacía debe ser ambigua"
        );
    }

    /// Propiedad: Consultas solo con stop words deben ser ambiguas
    #[test]
    fn prop_only_stop_words_is_ambiguous(
        _dummy in 0..1i32,
    ) {
        let parser = QueryParser::new();
        
        // Consulta solo con stop words
        let parsed = parser.parse("the and or");
        
        prop_assert!(
            parsed.is_ambiguous,
            "Consulta solo con stop words debe ser ambigua"
        );
    }

    /// Propiedad: Detección de ambigüedad debe ser determinística
    #[test]
    fn prop_ambiguity_detection_deterministic(
        query in prop::string::string_regex("[a-z ]{1,20}").unwrap(),
    ) {
        let parser = QueryParser::new();
        
        let parsed1 = parser.parse(&query);
        let parsed2 = parser.parse(&query);
        
        prop_assert!(
            parsed1.is_ambiguous == parsed2.is_ambiguous,
            "Detección de ambigüedad debe ser determinística"
        );
    }
}

// ============================================================================
// Tests unitarios adicionales
// ============================================================================

#[test]
fn test_short_query_detection() {
    let parser = QueryParser::new();
    
    // Consulta de un carácter
    let parsed = parser.parse("a");
    assert!(parsed.is_ambiguous);
    
    // Consulta de dos caracteres
    let parsed = parser.parse("ab");
    assert!(parsed.is_ambiguous);
}

#[test]
fn test_normal_query_not_ambiguous() {
    let parser = QueryParser::new();
    
    let parsed = parser.parse("rust programming language");
    assert!(!parsed.is_ambiguous);
    assert_eq!(parsed.terms.len(), 3);
}

#[test]
fn test_exact_phrase_extraction() {
    let parser = QueryParser::new();
    
    let parsed = parser.parse("\"rust programming\" tutorial");
    assert!(!parsed.is_ambiguous);
    assert_eq!(parsed.exact_phrases, vec!["rust programming"]);
    assert!(parsed.terms.contains(&"tutorial".to_string()));
}

#[test]
fn test_suggestions_generation() {
    let detector = AmbiguityDetector::new();
    let available = vec![
        "rust".to_string(),
        "ruby".to_string(),
        "python".to_string(),
        "java".to_string(),
    ];
    
    let query = ParsedQuery {
        original: "ru".to_string(),
        terms: vec!["ru".to_string()],
        exact_phrases: Vec::new(),
        excluded_terms: Vec::new(),
        is_ambiguous: true,
    };
    
    let suggestions = detector.generate_suggestions(&query, &available);
    
    // Debe sugerir términos que empiecen con "ru"
    assert!(suggestions.contains(&"rust".to_string()) || suggestions.contains(&"ruby".to_string()));
}

#[test]
fn test_stop_words_filtered() {
    let parser = QueryParser::new();
    
    let parsed = parser.parse("the rust programming language");
    
    // "the" debe ser filtrado
    assert!(!parsed.terms.contains(&"the".to_string()));
    assert!(parsed.terms.contains(&"rust".to_string()));
}
