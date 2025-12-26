//! # Procesador de Términos
//!
//! Normaliza y procesa términos para indexación full-text.

use regex::Regex;
use std::collections::HashSet;

/// Procesador de términos para indexación
pub struct TermProcessor {
    stopwords: HashSet<String>,
    min_term_length: usize,
    max_term_length: usize,
}

impl TermProcessor {
    /// Crea un nuevo procesador de términos con configuración por defecto
    pub fn new() -> Self {
        Self {
            stopwords: Self::default_stopwords(),
            min_term_length: 2,
            max_term_length: 50,
        }
    }

    /// Procesa texto y extrae términos normalizados
    ///
    /// # Parámetros
    /// - `text`: Texto a procesar
    ///
    /// # Retorna
    /// Vector de términos normalizados con sus posiciones
    pub fn process_text(&self, text: &str) -> Vec<(String, Vec<usize>)> {
        let mut term_positions: std::collections::HashMap<String, Vec<usize>> = 
            std::collections::HashMap::new();
        
        let words = self.tokenize(text);
        
        for (position, word) in words.iter().enumerate() {
            let normalized = self.normalize_term(word);
            
            if self.is_valid_term(&normalized) {
                term_positions
                    .entry(normalized)
                    .or_insert_with(Vec::new)
                    .push(position);
            }
        }
        
        term_positions.into_iter().collect()
    }

    /// Tokeniza texto en palabras
    fn tokenize(&self, text: &str) -> Vec<String> {
        let re = Regex::new(r"\b\w+\b").unwrap();
        re.find_iter(text)
            .map(|m| m.as_str().to_string())
            .collect()
    }

    /// Normaliza un término (lowercase, trim)
    fn normalize_term(&self, term: &str) -> String {
        term.to_lowercase().trim().to_string()
    }

    /// Verifica si un término es válido para indexación
    fn is_valid_term(&self, term: &str) -> bool {
        let len = term.len();
        len >= self.min_term_length 
            && len <= self.max_term_length 
            && !self.stopwords.contains(term)
    }

    /// Stopwords comunes en español e inglés
    fn default_stopwords() -> HashSet<String> {
        let words = vec![
            // Español
            "el", "la", "de", "que", "y", "a", "en", "un", "ser", "se", "no", "haber",
            "por", "con", "su", "para", "como", "estar", "tener", "le", "lo", "todo",
            "pero", "más", "hacer", "o", "poder", "decir", "este", "ir", "otro", "ese",
            "si", "me", "ya", "ver", "porque", "dar", "cuando", "él", "muy", "sin",
            // Inglés
            "the", "be", "to", "of", "and", "a", "in", "that", "have", "i", "it",
            "for", "not", "on", "with", "he", "as", "you", "do", "at", "this", "but",
            "his", "by", "from", "they", "we", "say", "her", "she", "or", "an", "will",
        ];
        
        words.into_iter().map(String::from).collect()
    }
}

impl Default for TermProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_basic() {
        let processor = TermProcessor::new();
        let text = "Hola mundo, esto es una prueba";
        let terms = processor.process_text(text);
        
        assert!(!terms.is_empty());
        assert!(terms.iter().any(|(t, _)| t == "hola"));
        assert!(terms.iter().any(|(t, _)| t == "mundo"));
    }

    #[test]
    fn test_stopwords_filtered() {
        let processor = TermProcessor::new();
        let text = "el perro y el gato";
        let terms = processor.process_text(text);
        
        // "el" y "y" son stopwords, no deben aparecer
        assert!(!terms.iter().any(|(t, _)| t == "el"));
        assert!(!terms.iter().any(|(t, _)| t == "y"));
        assert!(terms.iter().any(|(t, _)| t == "perro"));
    }
}
