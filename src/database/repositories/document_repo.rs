//! # Repositorio de Documentos
//!
//! Maneja operaciones CRUD para documentos.

use sqlx::{PgPool, query, query_as};
use uuid::Uuid;
use crate::error::Result;
use crate::database::models::Document;

/// Repositorio para documentos
pub struct DocumentRepository {
    pool: PgPool,
}

impl DocumentRepository {
    /// Crea una nueva instancia del repositorio
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Inserta un nuevo documento en la base de datos
    pub async fn insert(&self, document: &Document) -> Result<Uuid> {
        let row = query(
            r#"
            INSERT INTO documents (
                id, url, title, content, content_hash, language,
                crawled_at, status_code, content_type, content_length,
                domain, path, meta_description, word_count,
                readability_score, spam_score
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            RETURNING id
            "#
        )
        .bind(&document.id)
        .bind(&document.url)
        .bind(&document.title)
        .bind(&document.content)
        .bind(&document.content_hash)
        .bind(&document.language)
        .bind(&document.crawled_at)
        .bind(&document.status_code)
        .bind(&document.content_type)
        .bind(&document.content_length)
        .bind(&document.domain)
        .bind(&document.path)
        .bind(&document.meta_description)
        .bind(&document.word_count)
        .bind(&document.readability_score)
        .bind(&document.spam_score)
        .fetch_one(&self.pool)
        .await?;

        use sqlx::Row;
        Ok(row.try_get(0)?)
    }

    /// Busca un documento por su URL
    pub async fn find_by_url(&self, url: &str) -> Result<Option<Document>> {
        let document = query_as::<_, Document>(
            r#"
            SELECT 
                id, url, title, content, content_hash, language,
                crawled_at, last_modified, status_code, content_type,
                content_length, domain, path, meta_description,
                meta_keywords, canonical_url, word_count,
                readability_score, spam_score
            FROM documents
            WHERE url = $1
            "#
        )
        .bind(url)
        .fetch_optional(&self.pool)
        .await?;

        Ok(document)
    }

    /// Busca un documento por su ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Document>> {
        let document = query_as::<_, Document>(
            r#"
            SELECT 
                id, url, title, content, content_hash, language,
                crawled_at, last_modified, status_code, content_type,
                content_length, domain, path, meta_description,
                meta_keywords, canonical_url, word_count,
                readability_score, spam_score
            FROM documents
            WHERE id = $1
            "#
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(document)
    }

    /// Obtiene todos los documentos con paginación
    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<Document>> {
        let documents = query_as::<_, Document>(
            r#"
            SELECT 
                id, url, title, content, content_hash, language,
                crawled_at, last_modified, status_code, content_type,
                content_length, domain, path, meta_description,
                meta_keywords, canonical_url, word_count,
                readability_score, spam_score
            FROM documents
            ORDER BY crawled_at DESC
            LIMIT $1 OFFSET $2
            "#
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(documents)
    }

    /// Cuenta el total de documentos
    pub async fn count(&self) -> Result<i64> {
        let row = query("SELECT COUNT(*) FROM documents")
            .fetch_one(&self.pool)
            .await?;

        use sqlx::Row;
        Ok(row.try_get(0)?)
    }

    /// Actualiza un documento existente
    pub async fn update(&self, document: &Document) -> Result<()> {
        query(
            r#"
            UPDATE documents
            SET 
                title = $2, content = $3, content_hash = $4,
                language = $5, last_modified = $6, status_code = $7,
                content_type = $8, content_length = $9, domain = $10,
                path = $11, meta_description = $12, word_count = $13,
                readability_score = $14, spam_score = $15
            WHERE id = $1
            "#
        )
        .bind(&document.id)
        .bind(&document.title)
        .bind(&document.content)
        .bind(&document.content_hash)
        .bind(&document.language)
        .bind(&document.last_modified)
        .bind(&document.status_code)
        .bind(&document.content_type)
        .bind(&document.content_length)
        .bind(&document.domain)
        .bind(&document.path)
        .bind(&document.meta_description)
        .bind(&document.word_count)
        .bind(&document.readability_score)
        .bind(&document.spam_score)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Elimina un documento por su ID
    pub async fn delete(&self, id: Uuid) -> Result<()> {
        query("DELETE FROM documents WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
