//! # Indexador Full-Text
//!
//! Implementa indexación full-text con índice invertido y cálculo de scores.

use crate::database::{DatabasePool, Document};
use crate::error::Result;
use crate::indexer::{TermProcessor, TfIdfCalculator, Bm25Calculator};
use tracing::{info, debug};
use uuid::Uuid;

/// Indexador full-text que genera índice invertido
pub struct FullTextIndexer {
    pool: DatabasePool,
    term_processor: TermProcessor,
    bm25_calculator: Bm25Calculator,
}

impl FullTextIndexer {
    /// Crea una nueva instancia del indexador full-text
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            pool,
            term_processor: TermProcessor::new(),
            bm25_calculator: Bm25Calculator::new(),
        }
    }

    /// Extrae términos de un texto sin requerir conexión a BD
    /// 
    /// # Parámetros
    /// - `text`: Texto del cual extraer términos
    /// 
    /// # Retorna
    /// Vector de términos únicos extraídos del texto
    /// 
    /// # Ejemplo
    /// ```rust,ignore
    /// let terms = FullTextIndexer::extract_terms("Hola mundo");
    /// assert!(terms.contains(&"hola".to_string()));
    /// ```
    pub fn extract_terms(text: &str) -> Vec<String> {
        let processor = TermProcessor::new();
        processor.process_text(text)
            .into_iter()
            .map(|(term, _)| term)
            .collect()
    }

    /// Extrae términos con sus posiciones
    pub fn extract_terms_with_positions(text: &str) -> Vec<(String, Vec<usize>)> {
        let processor = TermProcessor::new();
        processor.process_text(text)
    }

    /// Indexa un documento en el índice full-text
    ///
    /// # Parámetros
    /// - `document`: Documento a indexar
    ///
    /// # Retorna
    /// `Result<()>` indicando éxito o error
    pub async fn index_document(&self, document: &Document) -> Result<()> {
        info!("Indexando documento: {}", document.url);

        // Combinar título y contenido para indexación
        let text = format!(
            "{} {}",
            document.title.as_deref().unwrap_or(""),
            document.content.as_deref().unwrap_or("")
        );

        // Procesar términos
        let terms = self.term_processor.process_text(&text);
        debug!("Extraídos {} términos únicos", terms.len());

        // Obtener estadísticas globales
        let total_docs = self.get_total_documents().await?;
        let avg_doc_length = self.get_average_document_length().await?;
        let doc_length = terms.iter().map(|(_, positions)| positions.len()).sum::<usize>() as i32;

        // Insertar términos y crear índice invertido
        for (term, positions) in terms {
            self.index_term(
                &term,
                &document.id,
                positions,
                doc_length,
                avg_doc_length,
                total_docs,
            ).await?;
        }

        info!("Documento indexado exitosamente: {}", document.url);
        Ok(())
    }

    /// Elimina todos los índices de un documento
    pub async fn remove_document(&self, document_id: &Uuid) -> Result<()> {
        sqlx::query("DELETE FROM inverted_index WHERE document_id = $1")
            .bind(document_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Indexa un término específico para un documento
    async fn index_term(
        &self,
        term: &str,
        document_id: &Uuid,
        positions: Vec<usize>,
        doc_length: i32,
        avg_doc_length: f32,
        total_docs: i64,
    ) -> Result<()> {
        // Obtener o crear el término
        let term_id = self.get_or_create_term(term).await?;
        
        // Obtener frecuencia de documento
        let doc_freq = self.get_document_frequency(&term_id).await?;
        
        // Calcular scores
        let term_frequency = positions.len() as i32;
        let tf_idf = TfIdfCalculator::calculate(term_frequency, doc_freq, total_docs);
        let bm25 = self.bm25_calculator.calculate(
            term_frequency,
            doc_length,
            avg_doc_length,
            doc_freq,
            total_docs,
        );

        // Convertir posiciones a array de i32
        let positions_i32: Vec<i32> = positions.iter().map(|&p| p as i32).collect();

        // Insertar en índice invertido
        sqlx::query(
            r#"
            INSERT INTO inverted_index (term_id, document_id, term_frequency, positions, tf_idf_score, bm25_score)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (term_id, document_id) 
            DO UPDATE SET 
                term_frequency = $3,
                positions = $4,
                tf_idf_score = $5,
                bm25_score = $6
            "#
        )
        .bind(term_id)
        .bind(document_id)
        .bind(term_frequency)
        .bind(&positions_i32)
        .bind(tf_idf)
        .bind(bm25)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Obtiene o crea un término en la tabla search_terms
    async fn get_or_create_term(&self, term: &str) -> Result<Uuid> {
        let result = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO search_terms (term, document_frequency, total_frequency)
            VALUES ($1, 0, 0)
            ON CONFLICT (term) DO UPDATE SET term = $1
            RETURNING id
            "#
        )
        .bind(term)
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }

    /// Obtiene la frecuencia de documento de un término
    async fn get_document_frequency(&self, term_id: &Uuid) -> Result<i32> {
        let result = sqlx::query_scalar::<_, Option<i32>>(
            "SELECT document_frequency FROM search_terms WHERE id = $1"
        )
        .bind(term_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.unwrap_or(0))
    }

    /// Obtiene el total de documentos indexados
    async fn get_total_documents(&self) -> Result<i64> {
        let result = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT COUNT(*) FROM documents"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result.unwrap_or(0))
    }

    /// Obtiene la longitud promedio de documentos
    async fn get_average_document_length(&self) -> Result<f32> {
        let result = sqlx::query_scalar::<_, Option<f64>>(
            "SELECT AVG(word_count) FROM documents"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result.unwrap_or(100.0) as f32)
    }
}
