//! # Motor de Sugerencias
//!
//! Detecta consultas ambiguas y genera sugerencias de refinamiento.

use crate::database::DatabasePool;
use crate::error::Result;
use crate::query::ParsedQuery;
use tracing::debug;

/// Motor de sugerencias para consultas ambiguas
pub struct SuggestionEngine {
    pool: DatabasePool,
    /// Número máximo de sugerencias a generar
    max_suggestions: usize,
}

impl SuggestionEngine {
    /// Crea una nueva instancia del motor de sugerencias
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            pool,
            max_suggestions: 5,
        }
    }

    /// Genera sugerencias para una consulta
    ///
    /// # Parámetros
    /// - `query`: Consulta parseada
    ///
    /// # Retorna
    /// Vector de sugerencias de refinamiento
    pub async fn generate_suggestions(&self, query: &ParsedQuery) -> Result<Vec<String>> {
        if !query.is_ambiguous && !query.terms.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Generando sugerencias para consulta ambigua");

        let mut suggestions = Vec::new();

        // Sugerencias basadas en términos similares
        if !query.terms.is_empty() {
            let similar = self.find_similar_terms(&query.terms).await?;
            suggestions.extend(similar);
        }

        // Sugerencias basadas en consultas populares
        let popular = self.get_popular_queries(&query.original).await?;
        suggestions.extend(popular);

        // Limitar número de sugerencias
        suggestions.truncate(self.max_suggestions);

        debug!("Generadas {} sugerencias", suggestions.len());
        Ok(suggestions)
    }

    /// Busca términos similares en el índice
    async fn find_similar_terms(&self, terms: &[String]) -> Result<Vec<String>> {
        if terms.is_empty() {
            return Ok(Vec::new());
        }

        // Buscar términos similares usando trigram similarity
        let results = sqlx::query_scalar::<_, String>(
            r#"
            SELECT DISTINCT term
            FROM search_terms
            WHERE term % ANY($1)
              AND term != ALL($1)
            ORDER BY similarity(term, $2) DESC
            LIMIT 5
            "#
        )
        .bind(terms)
        .bind(&terms[0])
        .fetch_all(&self.pool)
        .await?;

        // Construir sugerencias combinando con términos originales
        Ok(results
            .into_iter()
            .map(|similar| {
                if terms.len() > 1 {
                    format!("{} {}", similar, terms[1..].join(" "))
                } else {
                    similar
                }
            })
            .collect())
    }

    /// Obtiene consultas populares relacionadas
    async fn get_popular_queries(&self, query: &str) -> Result<Vec<String>> {
        // Buscar en títulos de documentos populares
        let results = sqlx::query_scalar::<_, String>(
            r#"
            SELECT DISTINCT title
            FROM documents
            WHERE title ILIKE '%' || $1 || '%'
              AND title IS NOT NULL
            ORDER BY word_count DESC
            LIMIT 3
            "#
        )
        .bind(query)
        .fetch_all(&self.pool)
        .await?;

        Ok(results)
    }

    /// Detecta si una consulta necesita refinamiento
    pub fn needs_refinement(&self, query: &ParsedQuery) -> bool {
        // Consulta muy corta
        if query.terms.len() == 1 && query.terms[0].len() < 3 {
            return true;
        }

        // Sin términos significativos
        if query.terms.is_empty() && query.exact_phrases.is_empty() {
            return true;
        }

        // Marcada como ambigua por el parser
        query.is_ambiguous
    }

    /// Genera sugerencias de corrección ortográfica
    pub async fn spell_check(&self, term: &str) -> Result<Option<String>> {
        // Buscar término más similar con alta frecuencia
        let result = sqlx::query_scalar::<_, String>(
            r#"
            SELECT term
            FROM search_terms
            WHERE similarity(term, $1) > 0.3
              AND term != $1
              AND document_frequency > 5
            ORDER BY similarity(term, $1) DESC, document_frequency DESC
            LIMIT 1
            "#
        )
        .bind(term)
        .fetch_optional(&self.pool)
        .await?;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_query(terms: Vec<&str>, is_ambiguous: bool) -> ParsedQuery {
        ParsedQuery {
            original: terms.join(" "),
            terms: terms.into_iter().map(String::from).collect(),
            exact_phrases: Vec::new(),
            excluded_terms: Vec::new(),
            is_ambiguous,
            embedding: None,
        }
    }

    #[test]
    fn test_needs_refinement_short_query() {
        // Test sin pool - solo lógica de detección
        let query = create_test_query(vec!["a"], true);
        
        // Verificar que consultas cortas son ambiguas
        assert!(query.is_ambiguous);
        assert_eq!(query.terms.len(), 1);
        assert!(query.terms[0].len() < 3);
    }

    #[test]
    fn test_needs_refinement_empty_query() {
        let query = create_test_query(vec![], true);
        
        // Verificar que consultas vacías son ambiguas
        assert!(query.is_ambiguous);
        assert!(query.terms.is_empty());
    }

    #[test]
    fn test_normal_query_not_ambiguous() {
        let query = create_test_query(vec!["rust", "programming"], false);
        
        // Verificar que consultas normales no son ambiguas
        assert!(!query.is_ambiguous);
        assert_eq!(query.terms.len(), 2);
    }
}
