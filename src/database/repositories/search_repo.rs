//! # Repositorio de Términos de Búsqueda
//!
//! Maneja operaciones para términos de búsqueda.

use sqlx::{PgPool, query, query_as};
use uuid::Uuid;
use crate::error::Result;
use crate::database::models::SearchTerm;

/// Repositorio para términos de búsqueda
pub struct SearchTermRepository {
    pool: PgPool,
}

impl SearchTermRepository {
    /// Crea una nueva instancia del repositorio
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Inserta o actualiza un término de búsqueda
    pub async fn upsert(&self, term: &SearchTerm) -> Result<Uuid> {
        let row = query(
            r#"
            INSERT INTO search_terms (
                id, term, document_frequency, total_frequency, idf_score
            )
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (term) DO UPDATE SET
                document_frequency = EXCLUDED.document_frequency,
                total_frequency = EXCLUDED.total_frequency,
                idf_score = EXCLUDED.idf_score
            RETURNING id
            "#
        )
        .bind(&term.id)
        .bind(&term.term)
        .bind(&term.document_frequency)
        .bind(&term.total_frequency)
        .bind(&term.idf_score)
        .fetch_one(&self.pool)
        .await?;

        use sqlx::Row;
        Ok(row.try_get(0)?)
    }

    /// Busca un término por su texto
    pub async fn find_by_term(&self, term: &str) -> Result<Option<SearchTerm>> {
        let search_term = query_as::<_, SearchTerm>(
            r#"
            SELECT 
                id, term, document_frequency, total_frequency,
                idf_score, created_at
            FROM search_terms
            WHERE term = $1
            "#
        )
        .bind(term)
        .fetch_optional(&self.pool)
        .await?;

        Ok(search_term)
    }
}
