//! # Cálculo de Scores de Relevancia
//!
//! Implementa algoritmos TF-IDF y BM25 para ranking de documentos.

/// Calculadora de TF-IDF (Term Frequency - Inverse Document Frequency)
pub struct TfIdfCalculator;

impl TfIdfCalculator {
    /// Calcula el score TF-IDF para un término en un documento
    ///
    /// # Parámetros
    /// - `term_frequency`: Frecuencia del término en el documento
    /// - `document_frequency`: Número de documentos que contienen el término
    /// - `total_documents`: Total de documentos en la colección
    ///
    /// # Retorna
    /// Score TF-IDF calculado
    pub fn calculate(
        term_frequency: i32,
        document_frequency: i32,
        total_documents: i64,
    ) -> f32 {
        let tf = Self::term_frequency(term_frequency);
        let idf = Self::inverse_document_frequency(document_frequency, total_documents);
        tf * idf
    }

    /// Calcula TF (Term Frequency) normalizado
    fn term_frequency(frequency: i32) -> f32 {
        if frequency == 0 {
            0.0
        } else {
            1.0 + (frequency as f32).ln()
        }
    }

    /// Calcula IDF (Inverse Document Frequency)
    fn inverse_document_frequency(doc_freq: i32, total_docs: i64) -> f32 {
        if doc_freq == 0 {
            0.0
        } else {
            ((total_docs as f32) / (doc_freq as f32)).ln()
        }
    }
}

/// Calculadora de BM25 (Best Matching 25)
pub struct Bm25Calculator {
    k1: f32,
    b: f32,
}

impl Bm25Calculator {
    /// Crea una nueva calculadora BM25 con parámetros por defecto
    pub fn new() -> Self {
        Self {
            k1: 1.5,  // Parámetro de saturación de frecuencia de término
            b: 0.75,  // Parámetro de normalización de longitud de documento
        }
    }

    /// Calcula el score BM25 para un término en un documento
    ///
    /// # Parámetros
    /// - `term_frequency`: Frecuencia del término en el documento
    /// - `document_length`: Longitud del documento (número de términos)
    /// - `avg_document_length`: Longitud promedio de documentos
    /// - `document_frequency`: Número de documentos que contienen el término
    /// - `total_documents`: Total de documentos en la colección
    ///
    /// # Retorna
    /// Score BM25 calculado
    pub fn calculate(
        &self,
        term_frequency: i32,
        document_length: i32,
        avg_document_length: f32,
        document_frequency: i32,
        total_documents: i64,
    ) -> f32 {
        let idf = self.idf(document_frequency, total_documents);
        let tf_component = self.tf_component(
            term_frequency,
            document_length,
            avg_document_length,
        );
        
        idf * tf_component
    }

    /// Calcula el componente IDF de BM25
    fn idf(&self, doc_freq: i32, total_docs: i64) -> f32 {
        let numerator = total_docs as f32 - doc_freq as f32 + 0.5;
        let denominator = doc_freq as f32 + 0.5;
        (numerator / denominator).ln()
    }

    /// Calcula el componente TF de BM25 con normalización de longitud
    fn tf_component(
        &self,
        term_freq: i32,
        doc_length: i32,
        avg_doc_length: f32,
    ) -> f32 {
        let tf = term_freq as f32;
        let length_norm = 1.0 - self.b + self.b * (doc_length as f32 / avg_doc_length);
        
        (tf * (self.k1 + 1.0)) / (tf + self.k1 * length_norm)
    }
}

impl Default for Bm25Calculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tfidf_basic() {
        let score = TfIdfCalculator::calculate(5, 10, 1000);
        assert!(score > 0.0);
    }

    #[test]
    fn test_tfidf_zero_frequency() {
        let score = TfIdfCalculator::calculate(0, 10, 1000);
        assert_eq!(score, 0.0);
    }

    #[test]
    fn test_bm25_basic() {
        let calculator = Bm25Calculator::new();
        let score = calculator.calculate(5, 100, 150.0, 10, 1000);
        assert!(score > 0.0);
    }

    #[test]
    fn test_bm25_higher_frequency_higher_score() {
        let calculator = Bm25Calculator::new();
        let score1 = calculator.calculate(2, 100, 150.0, 10, 1000);
        let score2 = calculator.calculate(5, 100, 150.0, 10, 1000);
        assert!(score2 > score1);
    }
}
