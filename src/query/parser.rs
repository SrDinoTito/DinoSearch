//! # Parser de Consultas
//!
//! Analiza y normaliza consultas de búsqueda, extrayendo términos,
//! operadores y frases exactas.

use std::collections::HashSet;

/// Consulta parseada con términos normalizados
#[derive(Debug, Clone)]
pub struct ParsedQuery {
    /// Consulta original
    pub original: String,
    /// Términos individuales normalizados
    pub terms: Vec<String>,
    /// Frases exactas (entre comillas)
    pub exact_phrases: Vec<String>,
    /// Términos excluidos (con -)
    pub excluded_terms: Vec<String>,
    /// Indica si la consulta es ambigua
    pub is_ambiguous: bool,
    /// Embedding de la consulta (si está disponible)
    pub embedding: Option<Vec<f32>>,
}

/// Parser de consultas de búsqueda
pub struct QueryParser {
    /// Palabras vacías a ignorar
    stop_words: HashSet<String>,
}

impl QueryParser {
    /// Crea una nueva instancia del parser
    pub fn new() -> Self {
        Self {
            stop_words: Self::default_stop_words(),
        }
    }

    /// Parsea una consulta de búsqueda
    ///
    /// # Parámetros
    /// - `query`: Texto de la consulta
    ///
    /// # Retorna
    /// `ParsedQuery` con términos analizados
    pub fn parse(&self, query: &str) -> ParsedQuery {
        let original = query.to_string();
        let mut terms = Vec::new();
        let mut exact_phrases = Vec::new();
        let mut excluded_terms = Vec::new();

        // Extraer frases exactas (entre comillas)
        let (remaining, phrases) = self.extract_exact_phrases(query);
        exact_phrases.extend(phrases);

        // Procesar términos restantes
        for word in remaining.split_whitespace() {
            let word = word.to_lowercase();
            
            // Términos excluidos
            if word.starts_with('-') && word.len() > 1 {
                let term = word[1..].to_string();
                if !self.stop_words.contains(&term) {
                    excluded_terms.push(term);
                }
                continue;
            }

            // Términos normales
            let cleaned = self.normalize_term(&word);
            if !cleaned.is_empty() && !self.stop_words.contains(&cleaned) {
                terms.push(cleaned);
            }
        }

        // Detectar ambigüedad
        let is_ambiguous = self.detect_ambiguity(&terms, &exact_phrases);

        ParsedQuery {
            original,
            terms,
            exact_phrases,
            excluded_terms,
            is_ambiguous,
            embedding: None,
        }
    }

    /// Extrae frases exactas entre comillas
    fn extract_exact_phrases(&self, query: &str) -> (String, Vec<String>) {
        let mut phrases = Vec::new();
        let mut remaining = query.to_string();
        
        // Buscar patrones "frase exacta"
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

    /// Normaliza un término (minúsculas, sin puntuación)
    fn normalize_term(&self, term: &str) -> String {
        term.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    }

    /// Detecta si una consulta es ambigua
    fn detect_ambiguity(&self, terms: &[String], phrases: &[String]) -> bool {
        // Consulta muy corta
        if terms.len() == 1 && phrases.is_empty() {
            return terms[0].len() < 4;
        }
        
        // Sin términos significativos
        terms.is_empty() && phrases.is_empty()
    }

    /// Palabras vacías por defecto (español e inglés)
    fn default_stop_words() -> HashSet<String> {
        let words = [
            // Español
            "el", "la", "los", "las", "un", "una", "unos", "unas",
            "de", "del", "al", "a", "en", "con", "por", "para",
            "y", "o", "que", "es", "son", "se", "su", "sus",
            // Inglés
            "the", "a", "an", "and", "or", "but", "in", "on",
            "at", "to", "for", "of", "with", "by", "is", "are",
        ];
        words.iter().map(|s| s.to_string()).collect()
    }
}

impl Default for QueryParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_query() {
        let parser = QueryParser::new();
        let parsed = parser.parse("rust programming");
        
        assert_eq!(parsed.terms, vec!["rust", "programming"]);
        assert!(parsed.exact_phrases.is_empty());
        assert!(!parsed.is_ambiguous);
    }

    #[test]
    fn test_parse_exact_phrase() {
        let parser = QueryParser::new();
        let parsed = parser.parse("\"rust programming\" tutorial");
        
        assert_eq!(parsed.exact_phrases, vec!["rust programming"]);
        assert!(parsed.terms.contains(&"tutorial".to_string()));
    }

    #[test]
    fn test_parse_excluded_terms() {
        let parser = QueryParser::new();
        let parsed = parser.parse("rust -java");
        
        assert_eq!(parsed.terms, vec!["rust"]);
        assert_eq!(parsed.excluded_terms, vec!["java"]);
    }

    #[test]
    fn test_stop_words_removed() {
        let parser = QueryParser::new();
        let parsed = parser.parse("the rust programming language");
        
        assert!(!parsed.terms.contains(&"the".to_string()));
        assert!(parsed.terms.contains(&"rust".to_string()));
    }
}
