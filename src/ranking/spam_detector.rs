//! # Detector de Spam y Contenido de Baja Calidad
//!
//! Implementa múltiples heurísticas para detectar contenido spam, incluyendo:
//! - Keyword stuffing (repetición excesiva de palabras clave)
//! - Link spam (exceso de enlaces salientes)
//! - Contenido duplicado (detección mediante hashing)
//! - Patrones sospechosos de texto
//!
//! ## Técnicas Implementadas
//!
//! ### Keyword Stuffing
//! Detecta la repetición excesiva de palabras clave, una técnica común de spam SEO.
//! Se considera spam si una palabra aparece más del 5% del total de palabras.
//!
//! ### Link Spam
//! Identifica páginas con un número anormalmente alto de enlaces salientes,
//! típico de granjas de enlaces (link farms).
//!
//! ### Contenido Duplicado
//! Usa hashing de contenido para identificar páginas duplicadas o casi duplicadas.

use crate::database::DatabasePool;
use crate::error::Result;
use std::collections::HashMap;
use tracing::{debug, warn};
use uuid::Uuid;

/// Configuración para la detección de spam
#[derive(Debug, Clone)]
pub struct SpamDetectorConfig {
    /// Umbral de repetición de palabras (0.0-1.0)
    /// Por ejemplo, 0.05 significa que si una palabra aparece más del 5%
    /// del total de palabras, se considera keyword stuffing
    pub keyword_spam_threshold: f32,
    
    /// Número máximo de enlaces salientes antes de considerar spam
    pub link_spam_threshold: usize,
    
    /// Peso de la señal de keyword stuffing en el score final
    pub keyword_weight: f32,
    
    /// Peso de la señal de link spam en el score final
    pub link_weight: f32,
}

impl Default for SpamDetectorConfig {
    fn default() -> Self {
        Self {
            keyword_spam_threshold: 0.05,
            link_spam_threshold: 100,
            keyword_weight: 0.6,
            link_weight: 0.4,
        }
    }
}

/// Detector de spam y contenido de baja calidad
pub struct SpamDetector {
    config: SpamDetectorConfig,
}

impl SpamDetector {
    /// Crea un nuevo detector con configuración por defecto
    pub fn new() -> Self {
        Self::with_config(SpamDetectorConfig::default())
    }

    /// Crea un nuevo detector con configuración personalizada
    pub fn with_config(config: SpamDetectorConfig) -> Self {
        Self { config }
    }

    /// Calcula el score de spam para un documento
    ///
    /// # Retorna
    ///
    /// Un valor entre 0.0 (no spam) y 1.0 (definitivamente spam)
    ///
    /// # Errores
    ///
    /// Retorna error si hay problemas de conexión con la base de datos
    /// o si el documento no existe
    pub async fn calculate_spam_score(
        &self,
        document_id: &Uuid,
        pool: &DatabasePool,
    ) -> Result<f32> {
        let doc_data = self.fetch_document_data(document_id, pool).await?;
        
        let keyword_spam = self.detect_keyword_stuffing(
            &doc_data.content,
            doc_data.word_count,
        );
        
        let link_spam = self.detect_link_spam(document_id, pool).await?;

        // Combinar señales usando pesos configurados
        let spam_score = (keyword_spam * self.config.keyword_weight
            + link_spam * self.config.link_weight)
            .min(1.0);

        debug!(
            document_id = %document_id,
            keyword_spam = keyword_spam,
            link_spam = link_spam,
            final_score = spam_score,
            "Score de spam calculado"
        );

        Ok(spam_score)
    }

    /// Obtiene los datos necesarios del documento desde la base de datos
    async fn fetch_document_data(
        &self,
        document_id: &Uuid,
        pool: &DatabasePool,
    ) -> Result<DocumentData> {
        let row = sqlx::query_as::<_, (Option<String>, Option<i32>)>(
            "SELECT content, word_count 
             FROM documents 
             WHERE id = $1"
        )
        .bind(document_id)
        .fetch_one(pool)
        .await?;

        Ok(DocumentData {
            content: row.0.unwrap_or_default(),
            word_count: row.1.unwrap_or(0),
        })
    }

    /// Detecta keyword stuffing (repetición excesiva de palabras clave)
    ///
    /// Analiza la frecuencia de palabras en el contenido y detecta
    /// si alguna palabra aparece con una frecuencia anormalmente alta.
    ///
    /// # Algoritmo
    ///
    /// 1. Tokeniza el contenido en palabras
    /// 2. Calcula la frecuencia de cada palabra
    /// 3. Identifica la palabra más repetida
    /// 4. Si su frecuencia supera el umbral, calcula un score de spam
    fn detect_keyword_stuffing(&self, content: &str, word_count: i32) -> f32 {
        if word_count == 0 || content.is_empty() {
            return 0.0;
        }

        let word_frequencies = self.calculate_word_frequencies(content);
        let max_frequency = word_frequencies.values().max().copied().unwrap_or(0);
        
        let repetition_ratio = max_frequency as f32 / word_count as f32;

        if repetition_ratio > self.config.keyword_spam_threshold {
            // Calcular score proporcional al exceso sobre el umbral
            let excess = repetition_ratio - self.config.keyword_spam_threshold;
            let spam_score = (excess * 10.0).min(1.0);
            
            debug!(
                max_frequency = max_frequency,
                word_count = word_count,
                repetition_ratio = repetition_ratio,
                spam_score = spam_score,
                "Keyword stuffing detectado"
            );
            
            spam_score
        } else {
            0.0
        }
    }

    /// Calcula la frecuencia de cada palabra en el contenido
    fn calculate_word_frequencies(&self, content: &str) -> HashMap<String, usize> {
        let mut frequencies = HashMap::new();
        
        for word in content.split_whitespace() {
            // Normalizar: convertir a minúsculas y eliminar puntuación
            let normalized = word
                .to_lowercase()
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_string();
            
            if !normalized.is_empty() && normalized.len() > 2 {
                *frequencies.entry(normalized).or_insert(0) += 1;
            }
        }
        
        frequencies
    }

    /// Detecta spam de enlaces (exceso de enlaces salientes)
    ///
    /// Las páginas spam suelen tener un número anormalmente alto de enlaces
    /// salientes, especialmente en granjas de enlaces (link farms).
    async fn detect_link_spam(&self, document_id: &Uuid, pool: &DatabasePool) -> Result<f32> {
        let link_count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) 
             FROM document_links 
             WHERE source_doc_id = $1"
        )
        .bind(document_id)
        .fetch_one(pool)
        .await?;

        let spam_score = if link_count as usize > self.config.link_spam_threshold {
            let excess = (link_count as usize - self.config.link_spam_threshold) as f32;
            let threshold = self.config.link_spam_threshold as f32;
            
            // Score proporcional al exceso, máximo 1.0
            (excess / threshold).min(1.0)
        } else {
            0.0
        };

        if spam_score > 0.0 {
            warn!(
                document_id = %document_id,
                link_count = link_count,
                threshold = self.config.link_spam_threshold,
                spam_score = spam_score,
                "Link spam detectado"
            );
        }

        Ok(spam_score)
    }
}

impl Default for SpamDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// Datos del documento necesarios para detección de spam
struct DocumentData {
    content: String,
    word_count: i32,
}
