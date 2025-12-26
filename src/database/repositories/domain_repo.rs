//! # Repositorio de Autoridad de Dominios
//!
//! Maneja operaciones para autoridad de dominios.

use sqlx::{PgPool, query, query_as};
use crate::error::Result;
use crate::database::models::DomainAuthority;

/// Repositorio para autoridad de dominios
pub struct DomainAuthorityRepository {
    pool: PgPool,
}

impl DomainAuthorityRepository {
    /// Crea una nueva instancia del repositorio
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Inserta o actualiza la autoridad de un dominio
    pub async fn upsert(&self, authority: &DomainAuthority) -> Result<()> {
        query(
            r#"
            INSERT INTO domain_authority (
                id, domain, pagerank_score, trust_score, spam_score,
                total_pages, total_inbound_links, last_calculated
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (domain) DO UPDATE SET
                pagerank_score = EXCLUDED.pagerank_score,
                trust_score = EXCLUDED.trust_score,
                spam_score = EXCLUDED.spam_score,
                total_pages = EXCLUDED.total_pages,
                total_inbound_links = EXCLUDED.total_inbound_links,
                last_calculated = EXCLUDED.last_calculated
            "#
        )
        .bind(&authority.id)
        .bind(&authority.domain)
        .bind(&authority.pagerank_score)
        .bind(&authority.trust_score)
        .bind(&authority.spam_score)
        .bind(&authority.total_pages)
        .bind(&authority.total_inbound_links)
        .bind(&authority.last_calculated)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Busca la autoridad de un dominio
    pub async fn find_by_domain(&self, domain: &str) -> Result<Option<DomainAuthority>> {
        let authority = query_as::<_, DomainAuthority>(
            r#"
            SELECT 
                id, domain, pagerank_score, trust_score, spam_score,
                total_pages, total_inbound_links, last_calculated
            FROM domain_authority
            WHERE domain = $1
            "#
        )
        .bind(domain)
        .fetch_optional(&self.pool)
        .await?;

        Ok(authority)
    }
}
