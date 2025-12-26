//! # Métricas de Calidad
//!
//! Calcula métricas de calidad para documentos.

/// Métricas de calidad de un documento
#[derive(Debug, Clone)]
pub struct QualityMetrics {
    pub readability_score: f32,
    pub spam_score: f32,
}

/// Calculador de métricas de calidad
pub struct QualityCalculator;

impl QualityCalculator {
    /// Crea una nueva instancia del calculador
    pub fn new() -> Self {
        Self
    }

    /// Calcula métricas de calidad para un texto
    pub fn calculate(&self, text: &str, word_count: usize) -> QualityMetrics {
        let readability_score = self.calculate_readability(text, word_count);
        let spam_score = self.calculate_spam_score(text);

        QualityMetrics {
            readability_score,
            spam_score,
        }
    }

    /// Calcula puntuación de legibilidad (simplificado)
    /// Basado en longitud promedio de palabras y oraciones
    fn calculate_readability(&self, text: &str, word_count: usize) -> f32 {
        if word_count == 0 {
            return 0.0;
        }

        let sentences = text.split(&['.', '!', '?'][..]).count();
        let avg_words_per_sentence = word_count as f32 / sentences.max(1) as f32;

        // Puntuación simple: mejor legibilidad con oraciones más cortas
        let score = 1.0 - (avg_words_per_sentence / 50.0).min(1.0);
        score.max(0.0).min(1.0)
    }

    /// Calcula puntuación de spam (simplificado)
    /// Detecta patrones comunes de spam
    fn calculate_spam_score(&self, text: &str) -> f32 {
        let text_lower = text.to_lowercase();
        let mut spam_indicators = 0;

        // Indicadores de spam
        let spam_keywords = vec![
            "click here", "buy now", "limited time", "act now",
            "free money", "winner", "congratulations", "viagra",
        ];

        for keyword in spam_keywords {
            if text_lower.contains(keyword) {
                spam_indicators += 1;
            }
        }

        // Detectar exceso de mayúsculas
        let uppercase_count = text.chars().filter(|c| c.is_uppercase()).count();
        let total_letters = text.chars().filter(|c| c.is_alphabetic()).count();
        
        if total_letters > 0 {
            let uppercase_ratio = uppercase_count as f32 / total_letters as f32;
            if uppercase_ratio > 0.5 {
                spam_indicators += 2;
            }
        }

        // Detectar exceso de signos de exclamación
        let exclamation_count = text.chars().filter(|c| *c == '!').count();
        if exclamation_count > 5 {
            spam_indicators += 1;
        }

        // Normalizar a 0.0-1.0
        (spam_indicators as f32 / 10.0).min(1.0)
    }
}

impl Default for QualityCalculator {
    fn default() -> Self {
        Self::new()
    }
}
