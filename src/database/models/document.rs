//! # Modelo de Documento
//!
//! Representa un documento web crawleado en la base de datos.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Representa un documento web crawleado
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Document {
    pub id: Uuid,
    pub url: String,
    pub title: Option<String>,
    pub content: Option<String>,
    pub content_hash: Option<String>,
    pub language: Option<String>,
    pub crawled_at: DateTime<Utc>,
    pub last_modified: Option<DateTime<Utc>>,
    pub status_code: Option<i32>,
    pub content_type: Option<String>,
    pub content_length: Option<i64>,
    pub domain: Option<String>,
    pub path: Option<String>,
    pub meta_description: Option<String>,
    pub meta_keywords: Option<Vec<String>>,
    pub canonical_url: Option<String>,
    pub word_count: Option<i32>,
    pub readability_score: Option<f32>,
    pub spam_score: f32,
    /// Embedding vectorial del contenido (768 dimensiones)
    #[sqlx(skip)]
    pub content_embedding: Option<Vec<f32>>,
}

impl Document {
    /// Crea una nueva instancia de Document
    pub fn new(url: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            url,
            title: None,
            content: None,
            content_hash: None,
            language: Some("es".to_string()),
            crawled_at: Utc::now(),
            last_modified: None,
            status_code: None,
            content_type: None,
            content_length: None,
            domain: None,
            path: None,
            meta_description: None,
            meta_keywords: None,
            canonical_url: None,
            word_count: None,
            readability_score: None,
            spam_score: 0.0,
            content_embedding: None,
        }
    }

    /// Establece el título del documento
    pub fn with_title(mut self, title: String) -> Self {
        self.title = Some(title);
        self
    }

    /// Establece el contenido del documento
    pub fn with_content(mut self, content: String) -> Self {
        self.content = Some(content);
        self
    }

    /// Establece el código de estado HTTP
    pub fn with_status_code(mut self, status_code: i32) -> Self {
        self.status_code = Some(status_code);
        self
    }

    /// Establece el dominio del documento
    pub fn with_domain(mut self, domain: String) -> Self {
        self.domain = Some(domain);
        self
    }

    /// Crea un documento placeholder con solo el ID
    ///
    /// Útil para resultados de búsqueda donde solo se necesita el ID
    /// y los datos completos se cargarán después.
    pub fn placeholder(id: Uuid) -> Self {
        Self {
            id,
            url: String::new(),
            title: None,
            content: None,
            content_hash: None,
            language: None,
            crawled_at: Utc::now(),
            last_modified: None,
            status_code: None,
            content_type: None,
            content_length: None,
            domain: None,
            path: None,
            meta_description: None,
            meta_keywords: None,
            canonical_url: None,
            word_count: None,
            readability_score: None,
            spam_score: 0.0,
            content_embedding: None,
        }
    }
}

/// Representa un enlace entre documentos
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DocumentLink {
    pub id: Uuid,
    pub source_doc_id: Uuid,
    pub target_doc_id: Option<Uuid>,
    pub target_url: String,
    pub anchor_text: Option<String>,
    pub link_type: String,
    pub discovered_at: DateTime<Utc>,
}

impl DocumentLink {
    /// Crea un nuevo enlace entre documentos
    pub fn new(source_doc_id: Uuid, target_url: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            source_doc_id,
            target_doc_id: None,
            target_url,
            anchor_text: None,
            link_type: "internal".to_string(),
            discovered_at: Utc::now(),
        }
    }
}
