//! # Ranker Multi-Señal
//!
//! Combina múltiples señales de ranking para producir un score final de relevancia.
//!
//! ## Señales Implementadas
//!
//! ### Relevancia Textual
//! Score basado en la coincidencia de términos de búsqueda con el contenido del documento.
//! Típicamente calculado usando TF-IDF o BM25.
//!
//! ### Autoridad de Página
//! Score basado en PageRank o métricas similares que miden la importancia
//! de una página basándose en su estructura de enlaces.
//!
//! ### Frescura Temporal
//! Score que favorece contenido más reciente, usando decaimiento exponencial
//! para penalizar documentos antiguos.
//!
//! ## Fórmula de Combinación
//!
//! ```text
//! Score_Final = w_r * Relevancia + w_a * Autoridad + w_f * Frescura
//! ```
//!
//! Donde w_r, w_a, w_f son pesos configurables que suman 1.0

use chrono::{DateTime, Utc};

/// Configuración de pesos para el ranking multi-señal
#[derive(Debug, Clone)]
pub struct MultiSignalConfig {
    /// Peso de la relevancia textual (0.0-1.0)
    pub relevance_weight: f32,
    
    /// Peso de la autoridad de página (0.0-1.0)
    pub authority_weight: f32,
    
    /// Peso de la frescura temporal (0.0-1.0)
    pub freshness_weight: f32,
    
    /// Vida media para el decaimiento de frescura (en días)
    /// Después de este período, el score de frescura se reduce a la mitad
    pub freshness_half_life_days: f32,
}

impl Default for MultiSignalConfig {
    fn default() -> Self {
        Self {
            relevance_weight: 0.5,
            authority_weight: 0.3,
            freshness_weight: 0.2,
            freshness_half_life_days: 180.0,
        }
    }
}

impl MultiSignalConfig {
    /// Valida que los pesos sumen aproximadamente 1.0
    pub fn validate(&self) -> Result<(), String> {
        let sum = self.relevance_weight + self.authority_weight + self.freshness_weight;
        
        if (sum - 1.0).abs() > 0.01 {
            return Err(format!(
                "Los pesos deben sumar 1.0, pero suman {}",
                sum
            ));
        }
        
        Ok(())
    }
}

/// Ranker que combina múltiples señales de relevancia
pub struct MultiSignalRanker {
    config: MultiSignalConfig,
}

impl MultiSignalRanker {
    /// Crea un nuevo ranker con configuración por defecto
    pub fn new() -> Self {
        Self::with_config(MultiSignalConfig::default())
    }

    /// Crea un nuevo ranker con configuración personalizada
    ///
    /// # Panics
    ///
    /// Entra en pánico si la configuración no es válida (pesos no suman 1.0)
    pub fn with_config(config: MultiSignalConfig) -> Self {
        config.validate().expect("Configuración de MultiSignalRanker inválida");
        Self { config }
    }

    /// Calcula el score final combinando múltiples señales
    ///
    /// # Parámetros
    ///
    /// - `relevance`: Score de relevancia textual (0.0-1.0)
    /// - `authority`: Score de autoridad/PageRank (0.0-1.0)
    /// - `freshness`: Score de frescura temporal (0.0-1.0)
    ///
    /// # Retorna
    ///
    /// Score final normalizado entre 0.0 y 1.0
    ///
    /// # Ejemplo
    ///
    /// ```rust
    /// use dino_search::ranking::MultiSignalRanker;
    ///
    /// let ranker = MultiSignalRanker::new();
    /// let score = ranker.calculate(0.9, 0.7, 0.5);
    /// assert!(score >= 0.0 && score <= 1.0);
    /// ```
    pub fn calculate(&self, relevance: f32, authority: f32, freshness: f32) -> f32 {
        let score = relevance * self.config.relevance_weight
            + authority * self.config.authority_weight
            + freshness * self.config.freshness_weight;
        
        // Asegurar que el score esté en el rango [0.0, 1.0]
        score.clamp(0.0, 1.0)
    }

    /// Calcula el score de frescura basado en la edad del documento
    ///
    /// Usa decaimiento exponencial para penalizar documentos antiguos:
    /// ```text
    /// freshness = e^(-ln(2) * days / half_life)
    /// ```
    ///
    /// # Parámetros
    ///
    /// - `days_old`: Edad del documento en días
    ///
    /// # Retorna
    ///
    /// Score de frescura entre 0.0 (muy antiguo) y 1.0 (muy reciente)
    ///
    /// # Ejemplo
    ///
    /// ```rust
    /// use dino_search::ranking::MultiSignalRanker;
    ///
    /// let ranker = MultiSignalRanker::new();
    /// 
    /// // Documento de 1 día: muy fresco
    /// let fresh = ranker.calculate_freshness_score(1);
    /// assert!(fresh > 0.99);
    ///
    /// // Documento de 180 días (vida media): score ~0.5
    /// let medium = ranker.calculate_freshness_score(180);
    /// assert!((medium - 0.5).abs() < 0.1);
    ///
    /// // Documento de 1 año: bastante antiguo
    /// let old = ranker.calculate_freshness_score(365);
    /// assert!(old < 0.3);
    /// ```
    pub fn calculate_freshness_score(&self, days_old: i64) -> f32 {
        if days_old < 0 {
            return 1.0; // Documentos "del futuro" se consideran frescos
        }
        
        // Decaimiento exponencial: score = e^(-ln(2) * days / half_life)
        // Esto garantiza que después de half_life días, el score sea 0.5
        let decay_constant = 2.0_f32.ln() / self.config.freshness_half_life_days;
        let score = (-decay_constant * days_old as f32).exp();
        
        score.clamp(0.0, 1.0)
    }

    /// Calcula el score de frescura desde una fecha específica
    ///
    /// # Parámetros
    ///
    /// - `document_date`: Fecha del documento
    ///
    /// # Retorna
    ///
    /// Score de frescura entre 0.0 y 1.0
    pub fn calculate_freshness_from_date(&self, document_date: DateTime<Utc>) -> f32 {
        let now = Utc::now();
        let duration = now.signed_duration_since(document_date);
        let days_old = duration.num_days();
        
        self.calculate_freshness_score(days_old)
    }

    /// Obtiene la configuración actual del ranker
    pub fn config(&self) -> &MultiSignalConfig {
        &self.config
    }
}

impl Default for MultiSignalRanker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_signal_calculation() {
        let ranker = MultiSignalRanker::new();
        
        // Test con valores máximos
        let score = ranker.calculate(1.0, 1.0, 1.0);
        assert!((score - 1.0).abs() < 0.001);
        
        // Test con valores mixtos
        let score = ranker.calculate(0.9, 0.7, 0.5);
        assert!(score >= 0.0 && score <= 1.0);
        assert!(score > 0.7); // Con relevancia alta, score debe ser alto
    }

    #[test]
    fn test_freshness_decay() {
        let ranker = MultiSignalRanker::new();
        
        let fresh = ranker.calculate_freshness_score(1);
        let medium = ranker.calculate_freshness_score(180);
        let old = ranker.calculate_freshness_score(365);
        
        // Documentos más frescos deben tener mayor score
        assert!(fresh > medium);
        assert!(medium > old);
        
        // Verificar valores aproximados
        assert!(fresh > 0.99);
        assert!((medium - 0.5).abs() < 0.1); // Vida media ~0.5
        assert!(old < 0.3);
    }

    #[test]
    fn test_config_validation() {
        // Configuración válida
        let valid_config = MultiSignalConfig {
            relevance_weight: 0.5,
            authority_weight: 0.3,
            freshness_weight: 0.2,
            freshness_half_life_days: 180.0,
        };
        assert!(valid_config.validate().is_ok());
        
        // Configuración inválida (no suma 1.0)
        let invalid_config = MultiSignalConfig {
            relevance_weight: 0.5,
            authority_weight: 0.5,
            freshness_weight: 0.5,
            freshness_half_life_days: 180.0,
        };
        assert!(invalid_config.validate().is_err());
    }
}
