//! # Buscador Full-Text
//!
//! Implementa búsqueda usando el índice invertido de PostgreSQL.

use crate::database::DatabasePool;
use crate::database::models::SearchFilters;
use crate::error::Result;
use crate::query::ParsedQuery;
use tracing::debug;
use uuid::Uuid;

/// Resultado de búsqueda full-text con score
#[derive(Debug, Clone)]
pub struct FullTextResult {
    pub document_id: Uuid,
    pub score: f32,
    pub matched_terms: Vec<String>,
}

/// Buscador full-text usando índice invertido
pub struct FullTextSearcher {
    pool: DatabasePool,
}

impl FullTextSearcher {
    /// Crea una nueva instancia del buscador
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }

    /// Ejecuta búsqueda full-text
    ///
    /// # Parámetros
    /// - `query`: Consulta parseada
    /// - `filters`: Filtros opcionales
    ///
    /// # Retorna
    /// Vector de resultados con scores BM25
    pub async fn search(
        &self,
        query: &ParsedQuery,
        filters: &Option<SearchFilters>,
    ) -> Result<Vec<FullTextResult>> {
        if query.terms.is_empty() && query.exact_phrases.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Ejecutando búsqueda full-text: {:?}", query.terms);

        // Construir consulta tsquery
        let tsquery = self.build_tsquery(query);
        
        // Ejecutar búsqueda con filtros
        let results = self.execute_search(&tsquery, filters).await?;
        
        debug!("Encontrados {} resultados full-text", results.len());
        Ok(results)
    }

    /// Construye una consulta tsquery para PostgreSQL
    fn build_tsquery(&self, query: &ParsedQuery) -> String {
        let mut parts = Vec::new();

        // Agregar términos individuales con OR
        for term in &query.terms {
            parts.push(format!("{}:*", term));
        }

        // Agregar frases exactas
        for phrase in &query.exact_phrases {
            let phrase_terms: Vec<&str> = phrase.split_whitespace().collect();
            if !phrase_terms.is_empty() {
                let phrase_query = phrase_terms.join(" <-> ");
                parts.push(format!("({})", phrase_query));
            }
        }

        if parts.is_empty() {
            return String::new();
        }

        parts.join(" | ")
    }

    /// Ejecuta la búsqueda en la base de datos
    async fn execute_search(
        &self,
        tsquery: &str,
        filters: &Option<SearchFilters>,
    ) -> Result<Vec<FullTextResult>> {
        if tsquery.is_empty() {
            return Ok(Vec::new());
        }

        // Construir query SQL con filtros
        let mut sql = String::from(
            r#"
            SELECT 
                d.id,
                ts_rank_cd(d.search_vector, to_tsquery('spanish', $1)) as rank,
                COALESCE(
                    (SELECT array_agg(DISTINCT st.term)
                     FROM inverted_index ii
                     JOIN search_terms st ON ii.term_id = st.id
                     WHERE ii.document_id = d.id),
                    ARRAY[]::text[]
                ) as matched_terms
            FROM documents d
            WHERE d.search_vector @@ to_tsquery('spanish', $1)
            "#
        );

        // Agregar filtros
        if let Some(ref f) = filters {
            if f.language.is_some() {
                sql.push_str(" AND d.language = $2");
            }
            if f.domain.is_some() {
                sql.push_str(" AND d.domain = $3");
            }
        }

        sql.push_str(" ORDER BY rank DESC LIMIT 100");

        // Ejecutar query
        let rows = sqlx::query_as::<_, (Uuid, Option<f32>, Vec<String>)>(&sql)
            .bind(tsquery)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(|(id, score, terms)| FullTextResult {
                document_id: id,
                score: score.unwrap_or(0.0),
                matched_terms: terms,
            })
            .collect())
    }

    /// Busca documentos por términos usando índice invertido
    pub async fn search_by_terms(&self, terms: &[String]) -> Result<Vec<FullTextResult>> {
        if terms.is_empty() {
            return Ok(Vec::new());
        }

        let results = sqlx::query_as::<_, (Uuid, f32)>(
            r#"
            SELECT 
                ii.document_id,
                SUM(ii.bm25_score) as total_score
            FROM inverted_index ii
            JOIN search_terms st ON ii.term_id = st.id
            WHERE st.term = ANY($1)
            GROUP BY ii.document_id
            ORDER BY total_score DESC
            LIMIT 100
            "#
        )
        .bind(terms)
        .fetch_all(&self.pool)
        .await?;

        Ok(results
            .into_iter()
            .map(|(id, score)| FullTextResult {
                document_id: id,
                score,
                matched_terms: terms.to_vec(),
            })
            .collect())
    }
}
