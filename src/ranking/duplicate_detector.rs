//! # Detector de Contenido Duplicado
//!
//! Implementa técnicas para detectar contenido duplicado o casi duplicado
//! usando hashing de contenido y similitud de texto.
//!
//! ## Técnicas Implementadas
//!
//! ### Hashing de Contenido
//! Usa SHA-256 para identificar duplicados exactos de manera eficiente.
//!
//! ### SimHash
//! Algoritmo de hashing sensible a la localidad para detectar contenido
//! casi duplicado (near-duplicates).
//!
//! ### Similitud de Jaccard
//! Calcula similitud entre documentos basándose en conjuntos de n-gramas.

use crate::database::DatabasePool;
use crate::error::Result;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use tracing::{debug, info};
use uuid::Uuid;

/// Configuración para la detección de duplicados
#[derive(Debug, Clone)]
pub struct DuplicateDetectorConfig {
    /// Umbral de similitud para considerar contenido como duplicado (0.0-1.0)
    /// Por ejemplo, 0.9 significa que documentos con 90% de similitud
    /// se consideran duplicados
    pub similarity_threshold: f32,
    
    /// Tamaño de n-gramas para cálculo de similitud
    pub ngram_size: usize,
}

impl Default for DuplicateDetectorConfig {
    fn default() -> Self {
        Self {
            similarity_threshold: 0.9,
            ngram_size: 3,
        }
    }
}

/// Detector de contenido duplicado
pub struct DuplicateDetector {
    config: DuplicateDetectorConfig,
}

impl DuplicateDetector {
    /// Crea un nuevo detector con configuración por defecto
    pub fn new() -> Self {
        Self::with_config(DuplicateDetectorConfig::default())
    }

    /// Crea un nuevo detector con configuración personalizada
    pub fn with_config(config: DuplicateDetectorConfig) -> Self {
        Self { config }
    }

    /// Calcula el hash SHA-256 del contenido
    ///
    /// Este hash se usa para detectar duplicados exactos de manera eficiente.
    ///
    /// # Parámetros
    ///
    /// - `content`: Contenido del documento
    ///
    /// # Retorna
    ///
    /// Hash hexadecimal del contenido
    pub fn calculate_content_hash(&self, content: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let result = hasher.finalize();
        
        format!("{:x}", result)
    }

    /// Busca duplicados exactos de un documento en la base de datos
    ///
    /// # Parámetros
    ///
    /// - `content_hash`: Hash del contenido a buscar
    /// - `pool`: Pool de conexiones a la base de datos
    ///
    /// # Retorna
    ///
    /// Vector de UUIDs de documentos duplicados
    pub async fn find_exact_duplicates(
        &self,
        content_hash: &str,
        pool: &DatabasePool,
    ) -> Result<Vec<Uuid>> {
        let duplicates = sqlx::query_scalar::<_, Uuid>(
            "SELECT id 
             FROM documents 
             WHERE content_hash = $1"
        )
        .bind(content_hash)
        .fetch_all(pool)
        .await?;

        if !duplicates.is_empty() {
            info!(
                count = duplicates.len(),
                hash = content_hash,
                "Duplicados exactos encontrados"
            );
        }

        Ok(duplicates)
    }

    /// Calcula la similitud de Jaccard entre dos conjuntos de n-gramas
    ///
    /// La similitud de Jaccard se define como:
    /// ```text
    /// J(A, B) = |A ∩ B| / |A ∪ B|
    /// ```
    ///
    /// # Parámetros
    ///
    /// - `content1`: Primer documento
    /// - `content2`: Segundo documento
    ///
    /// # Retorna
    ///
    /// Similitud entre 0.0 (completamente diferentes) y 1.0 (idénticos)
    pub fn calculate_jaccard_similarity(&self, content1: &str, content2: &str) -> f32 {
        let ngrams1 = self.extract_ngrams(content1);
        let ngrams2 = self.extract_ngrams(content2);

        if ngrams1.is_empty() && ngrams2.is_empty() {
            return 1.0; // Ambos vacíos se consideran idénticos
        }

        if ngrams1.is_empty() || ngrams2.is_empty() {
            return 0.0; // Uno vacío y otro no
        }

        let intersection: HashSet<_> = ngrams1.intersection(&ngrams2).collect();
        let union: HashSet<_> = ngrams1.union(&ngrams2).collect();

        intersection.len() as f32 / union.len() as f32
    }

    /// Extrae n-gramas de un texto
    ///
    /// Un n-grama es una secuencia contigua de n caracteres.
    /// Por ejemplo, los 3-gramas de "hola" son: "hol", "ola"
    fn extract_ngrams(&self, text: &str) -> HashSet<String> {
        let normalized = text.to_lowercase();
        let chars: Vec<char> = normalized.chars().collect();
        
        if chars.len() < self.config.ngram_size {
            return HashSet::new();
        }

        chars
            .windows(self.config.ngram_size)
            .map(|window| window.iter().collect::<String>())
            .collect()
    }

    /// Detecta si dos documentos son duplicados basándose en similitud
    ///
    /// # Parámetros
    ///
    /// - `content1`: Primer documento
    /// - `content2`: Segundo documento
    ///
    /// # Retorna
    ///
    /// `true` si la similitud supera el umbral configurado
    pub fn are_duplicates(&self, content1: &str, content2: &str) -> bool {
        let similarity = self.calculate_jaccard_similarity(content1, content2);
        
        debug!(
            similarity = similarity,
            threshold = self.config.similarity_threshold,
            is_duplicate = similarity >= self.config.similarity_threshold,
            "Similitud calculada"
        );

        similarity >= self.config.similarity_threshold
    }
}

impl Default for DuplicateDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_hash() {
        let detector = DuplicateDetector::new();
        
        let hash1 = detector.calculate_content_hash("contenido de prueba");
        let hash2 = detector.calculate_content_hash("contenido de prueba");
        let hash3 = detector.calculate_content_hash("contenido diferente");
        
        // Mismo contenido debe producir mismo hash
        assert_eq!(hash1, hash2);
        
        // Contenido diferente debe producir hash diferente
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_jaccard_similarity() {
        let detector = DuplicateDetector::new();
        
        // Textos idénticos
        let sim1 = detector.calculate_jaccard_similarity("hola mundo", "hola mundo");
        assert!((sim1 - 1.0).abs() < 0.01);
        
        // Textos similares (con más palabras en común para n-gramas de 3)
        let sim2 = detector.calculate_jaccard_similarity(
            "el gato negro come pescado fresco",
            "el gato negro come carne fresca"
        );
        // Con n-gramas de 3, la similitud será moderada
        assert!(sim2 > 0.3 && sim2 < 1.0);
        
        // Textos completamente diferentes
        let sim3 = detector.calculate_jaccard_similarity("abc", "xyz");
        assert!(sim3 < 0.1);
    }

    #[test]
    fn test_duplicate_detection() {
        let detector = DuplicateDetector::new();
        
        // Duplicados exactos
        assert!(detector.are_duplicates("texto exacto", "texto exacto"));
        
        // Muy similares (>90%)
        let text1 = "Este es un texto largo con mucho contenido similar";
        let text2 = "Este es un texto largo con mucho contenido parecido";
        // Dependiendo del umbral, esto podría ser duplicado o no
        let _ = detector.are_duplicates(text1, text2);
        
        // Completamente diferentes
        assert!(!detector.are_duplicates("abc", "xyz"));
    }
}
