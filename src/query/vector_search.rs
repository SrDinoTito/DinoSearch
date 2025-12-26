//! # Buscador Vectorial
//!
//! Implementa búsqueda por similitud semántica usando embeddings.

use crate::database::DatabasePool;
use crate::database::models::SearchFilters;
use crate::error::Result;
use crate::query::ParsedQuery;
use tracing::debug;
use uuid::Uuid;

/// Resultado de búsqueda vectorial con similitud
#[derive(Debug, Clone)]
pub struct VectorResult {
    pub document_id: Uuid,
    pub similarity: f32,
}

/// Buscador vectorial usando similitud de coseno
pub struct VectorSearcher {
    pool: DatabasePool,
    /// Dimensión de los embeddings
    embedding_dim: usize,
}

impl VectorSearcher {
    /// Crea una nueva instancia del buscador vectorial
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            pool,
            embedding_dim: 768, // Dimensión estándar para modelos BERT
        }
    }

    /// Ejecuta búsqueda vectorial
    ///
    /// # Parámetros
    /// - `query`: Consulta parseada (debe tener embedding)
    /// - `filters`: Filtros opcionales
    ///
    /// # Retorna
    /// Vector de resultados ordenados por similitud
    pub async fn search(
        &self,
        query: &ParsedQuery,
        filters: &Option<SearchFilters>,
    ) -> Result<Vec<VectorResult>> {
        // Si no hay embedding, generar uno simple basado en términos
        let embedding = match &query.embedding {
            Some(emb) => emb.clone(),
            None => self.generate_simple_embedding(&query.terms),
        };

        if embedding.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Ejecutando búsqueda vectorial");
        
        let results = self.search_by_embedding(&embedding, filters).await?;
        
        debug!("Encontrados {} resultados vectoriales", results.len());
        Ok(results)
    }

    /// Busca documentos por similitud de embedding
    async fn search_by_embedding(
        &self,
        embedding: &[f32],
        filters: &Option<SearchFilters>,
    ) -> Result<Vec<VectorResult>> {
        // Formatear embedding para pgvector
        let embedding_str = format!(
            "[{}]",
            embedding
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );

        // Construir query con filtros
        let mut sql = String::from(
            r#"
            SELECT 
                id,
                1 - (content_embedding <=> $1::vector) as similarity
            FROM documents
            WHERE content_embedding IS NOT NULL
            "#
        );

        // Agregar filtros
        if let Some(ref f) = filters {
            if f.language.is_some() {
                sql.push_str(" AND language = $2");
            }
            if f.domain.is_some() {
                sql.push_str(" AND domain = $3");
            }
        }

        sql.push_str(" ORDER BY content_embedding <=> $1::vector LIMIT 100");

        let rows = sqlx::query_as::<_, (Uuid, Option<f64>)>(&sql)
            .bind(&embedding_str)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(|(id, sim)| VectorResult {
                document_id: id,
                similarity: sim.unwrap_or(0.0) as f32,
            })
            .collect())
    }

    /// Genera un embedding simple basado en términos
    ///
    /// Nota: En producción, esto debería usar un modelo de ML real
    fn generate_simple_embedding(&self, terms: &[String]) -> Vec<f32> {
        if terms.is_empty() {
            return Vec::new();
        }

        // Embedding simple basado en hash de términos
        // En producción, usar un modelo como sentence-transformers
        let mut embedding = vec![0.0f32; self.embedding_dim];
        
        for (i, term) in terms.iter().enumerate() {
            let hash = self.simple_hash(term);
            let idx = (hash as usize) % self.embedding_dim;
            embedding[idx] += 1.0 / (i + 1) as f32;
        }

        // Normalizar
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for val in &mut embedding {
                *val /= norm;
            }
        }

        embedding
    }

    /// Hash simple para generar índices
    fn simple_hash(&self, s: &str) -> u64 {
        let mut hash: u64 = 5381;
        for c in s.chars() {
            hash = hash.wrapping_mul(33).wrapping_add(c as u64);
        }
        hash
    }

    /// Busca documentos similares a un documento dado
    pub async fn find_similar(&self, document_id: &Uuid, limit: i64) -> Result<Vec<VectorResult>> {
        let results = sqlx::query_as::<_, (Uuid, Option<f64>)>(
            r#"
            SELECT 
                d2.id,
                1 - (d1.content_embedding <=> d2.content_embedding) as similarity
            FROM documents d1
            CROSS JOIN documents d2
            WHERE d1.id = $1 
              AND d2.id != $1
              AND d1.content_embedding IS NOT NULL
              AND d2.content_embedding IS NOT NULL
            ORDER BY d1.content_embedding <=> d2.content_embedding
            LIMIT $2
            "#
        )
        .bind(document_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(results
            .into_iter()
            .map(|(id, sim)| VectorResult {
                document_id: id,
                similarity: sim.unwrap_or(0.0) as f32,
            })
            .collect())
    }
}
