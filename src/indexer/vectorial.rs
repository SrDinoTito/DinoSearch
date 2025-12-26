//! # Indexador Vectorial
//!
//! Implementa indexación vectorial usando embeddings almacenados en PostgreSQL.

use crate::database::{DatabasePool, Document};
use crate::error::Result;
use tracing::{info, debug};
use uuid::Uuid;

/// Dimensión por defecto de los embeddings (modelo all-MiniLM-L6-v2)
const DEFAULT_EMBEDDING_DIM: usize = 384;

/// Indexador vectorial para embeddings
pub struct VectorIndexer {
    pool: DatabasePool,
}

impl VectorIndexer {
    /// Crea una nueva instancia del indexador vectorial
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }

    /// Genera un embedding simple para texto sin requerir modelo ML
    /// 
    /// Esta es una implementación simplificada que genera embeddings
    /// basados en características del texto. Para producción, usar
    /// un modelo de embeddings real como sentence-transformers.
    /// 
    /// # Parámetros
    /// - `text`: Texto para generar embedding
    /// 
    /// # Retorna
    /// Vector de f32 con el embedding generado
    pub fn generate_embedding(text: &str) -> Vec<f32> {
        if text.trim().is_empty() {
            return vec![0.0; DEFAULT_EMBEDDING_DIM];
        }

        let mut embedding = vec![0.0f32; DEFAULT_EMBEDDING_DIM];
        let text_lower = text.to_lowercase();
        let chars: Vec<char> = text_lower.chars().collect();
        
        // Generar embedding basado en características del texto
        for (i, chunk) in chars.chunks(3).enumerate() {
            let idx = i % DEFAULT_EMBEDDING_DIM;
            let value: f32 = chunk.iter()
                .map(|c| (*c as u32) as f32)
                .sum::<f32>() / 1000.0;
            embedding[idx] += value;
        }
        
        // Normalizar el vector
        let magnitude: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if magnitude > 0.0 {
            for val in &mut embedding {
                *val /= magnitude;
            }
        }
        
        embedding
    }

    /// Calcula la similitud de coseno entre dos embeddings
    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }
        
        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        
        if mag_a > 0.0 && mag_b > 0.0 {
            dot_product / (mag_a * mag_b)
        } else {
            0.0
        }
    }

    /// Indexa un documento vectorialmente
    ///
    /// # Parámetros
    /// - `document`: Documento con embeddings a indexar
    ///
    /// # Retorna
    /// `Result<()>` indicando éxito o error
    ///
    /// # Nota
    /// El documento debe tener el campo `content_embedding` poblado.
    /// Si no tiene embeddings, se omite la indexación vectorial.
    pub async fn index_document(&self, document: &Document) -> Result<()> {
        if document.content_embedding.is_none() {
            debug!(
                "Documento {} no tiene embeddings, omitiendo indexación vectorial",
                document.url
            );
            return Ok(());
        }

        info!("Indexando vectorialmente documento: {}", document.url);

        // Los embeddings ya están almacenados en la tabla documents
        // Solo necesitamos asegurarnos de que el índice vectorial esté actualizado
        // PostgreSQL con pgvector maneja esto automáticamente con el índice ivfflat

        // Actualizar el campo content_embedding si es necesario
        if let Some(ref embedding) = document.content_embedding {
            self.update_document_embedding(&document.id, embedding).await?;
        }

        info!("Documento indexado vectorialmente: {}", document.url);
        Ok(())
    }

    /// Actualiza el embedding de un documento
    async fn update_document_embedding(
        &self,
        document_id: &Uuid,
        embedding: &[f32],
    ) -> Result<()> {
        // Convertir Vec<f32> a formato pgvector
        let embedding_str = format!(
            "[{}]",
            embedding
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );

        sqlx::query(
            r#"
            UPDATE documents 
            SET content_embedding = $1::vector
            WHERE id = $2
            "#
        )
        .bind(embedding_str)
        .bind(document_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Elimina el embedding de un documento
    pub async fn remove_document(&self, document_id: &Uuid) -> Result<()> {
        sqlx::query("UPDATE documents SET content_embedding = NULL WHERE id = $1")
            .bind(document_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Busca documentos similares usando similitud de coseno
    ///
    /// # Parámetros
    /// - `query_embedding`: Vector de embedding de la consulta
    /// - `limit`: Número máximo de resultados
    ///
    /// # Retorna
    /// Vector de IDs de documentos ordenados por similitud
    pub async fn search_similar(
        &self,
        query_embedding: &[f32],
        limit: i64,
    ) -> Result<Vec<(Uuid, f32)>> {
        let embedding_str = format!(
            "[{}]",
            query_embedding
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );

        let results = sqlx::query_as::<_, (Uuid, Option<f64>)>(
            r#"
            SELECT 
                id,
                1 - (content_embedding <=> $1::vector) as similarity
            FROM documents
            WHERE content_embedding IS NOT NULL
            ORDER BY content_embedding <=> $1::vector
            LIMIT $2
            "#
        )
        .bind(embedding_str)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(results
            .into_iter()
            .map(|(id, sim)| (id, sim.unwrap_or(0.0) as f32))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_format() {
        let embedding = vec![0.1, 0.2, 0.3];
        let formatted = format!(
            "[{}]",
            embedding
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );
        assert_eq!(formatted, "[0.1,0.2,0.3]");
    }
}
