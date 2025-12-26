//! # Módulo de Análisis de Contenido
//!
//! Proporciona herramientas para analizar y extraer información de documentos.

mod content_extractor;
mod quality_metrics;
mod entity_extractor;

pub use content_extractor::*;
pub use quality_metrics::*;
pub use entity_extractor::*;

use crate::error::Result;

/// Servicio completo de análisis de contenido
pub struct ContentAnalyzer {
    extractor: ContentExtractor,
    quality_calculator: QualityCalculator,
    entity_extractor: EntityExtractor,
}

impl ContentAnalyzer {
    /// Crea una nueva instancia del analizador
    pub fn new() -> Self {
        Self {
            extractor: ContentExtractor::new(),
            quality_calculator: QualityCalculator::new(),
            entity_extractor: EntityExtractor::new(),
        }
    }

    /// Analiza un documento HTML completo
    pub fn analyze(&self, html: &str) -> Result<AnalysisResult> {
        // Extraer contenido
        let content = self.extractor.extract(html)?;

        // Calcular métricas de calidad
        let quality = self.quality_calculator.calculate(&content.text, content.word_count);

        // Extraer entidades
        let entities = self.entity_extractor.extract(&content.text);

        Ok(AnalysisResult {
            content,
            quality,
            entities,
        })
    }
}

impl Default for ContentAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// Resultado del análisis de contenido
#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub content: ExtractedContent,
    pub quality: QualityMetrics,
    pub entities: Vec<NamedEntity>,
}
