//! # Módulo de Ranking y Autoridad
//!
//! Este módulo implementa algoritmos avanzados de ranking para ordenar
//! resultados de búsqueda basándose en múltiples señales de calidad y relevancia.
//!
//! ## Componentes Principales
//!
//! - **PageRank**: Calcula la autoridad de páginas basándose en la estructura de enlaces
//! - **Spam Detector**: Identifica contenido spam y de baja calidad
//! - **Duplicate Detector**: Detecta contenido duplicado o casi duplicado
//! - **Multi-Signal Ranker**: Combina múltiples señales (relevancia, autoridad, frescura)
//!
//! ## Uso
//!
//! ```rust,ignore
//! use dino_search::ranking::RankingSystem;
//! use dino_search::database::DatabasePool;
//!
//! async fn example(pool: DatabasePool) -> Result<(), Box<dyn std::error::Error>> {
//!     let ranking = RankingSystem::new(pool);
//!     let document_id = uuid::Uuid::new_v4();
//!     
//!     // Calcular PageRank para todos los documentos
//!     ranking.calculate_pagerank().await?;
//!     
//!     // Detectar spam en un documento específico
//!     let spam_score = ranking.detect_spam(&document_id).await?;
//!     
//!     // Calcular score multi-señal
//!     let final_score = ranking.calculate_multi_signal_score(0.9, 0.7, 0.5);
//!     
//!     Ok(())
//! }
//! ```

pub mod duplicate_detector;
pub mod multi_signal;
pub mod pagerank;
pub mod spam_detector;

pub use duplicate_detector::{DuplicateDetector, DuplicateDetectorConfig};
pub use multi_signal::{MultiSignalConfig, MultiSignalRanker};
pub use pagerank::{PageRankCalculator, PageRankConfig};
pub use spam_detector::{SpamDetector, SpamDetectorConfig};

use crate::database::DatabasePool;
use crate::error::Result;
use tracing::info;
use uuid::Uuid;

/// Sistema de ranking completo que integra todos los componentes
///
/// Este sistema proporciona una interfaz unificada para:
/// - Calcular PageRank de documentos
/// - Detectar spam y contenido de baja calidad
/// - Detectar contenido duplicado
/// - Combinar múltiples señales de ranking
pub struct RankingSystem {
    pool: DatabasePool,
    pagerank: PageRankCalculator,
    spam_detector: SpamDetector,
    duplicate_detector: DuplicateDetector,
    multi_signal: MultiSignalRanker,
}

impl RankingSystem {
    /// Crea un nuevo sistema de ranking con configuración por defecto
    ///
    /// # Parámetros
    ///
    /// - `pool`: Pool de conexiones a la base de datos
    pub fn new(pool: DatabasePool) -> Self {
        info!("Inicializando sistema de ranking");
        
        Self {
            pagerank: PageRankCalculator::new(pool.clone()),
            spam_detector: SpamDetector::new(),
            duplicate_detector: DuplicateDetector::new(),
            multi_signal: MultiSignalRanker::new(),
            pool,
        }
    }

    /// Crea un nuevo sistema de ranking con configuración personalizada
    pub fn with_config(
        pool: DatabasePool,
        pagerank_config: PageRankConfig,
        spam_config: SpamDetectorConfig,
        duplicate_config: DuplicateDetectorConfig,
        multi_signal_config: MultiSignalConfig,
    ) -> Self {
        info!("Inicializando sistema de ranking con configuración personalizada");
        
        Self {
            pagerank: PageRankCalculator::with_config(pool.clone(), pagerank_config),
            spam_detector: SpamDetector::with_config(spam_config),
            duplicate_detector: DuplicateDetector::with_config(duplicate_config),
            multi_signal: MultiSignalRanker::with_config(multi_signal_config),
            pool,
        }
    }

    /// Calcula PageRank para todos los documentos en la base de datos
    ///
    /// Este proceso puede tardar varios minutos dependiendo del tamaño
    /// del grafo de enlaces.
    ///
    /// # Errores
    ///
    /// Retorna error si hay problemas de conexión con la base de datos
    /// o si el grafo de enlaces está malformado
    pub async fn calculate_pagerank(&self) -> Result<()> {
        info!("Iniciando cálculo de PageRank para todos los documentos");
        self.pagerank.calculate_all().await
    }

    /// Detecta spam en un documento específico
    ///
    /// # Parámetros
    ///
    /// - `document_id`: UUID del documento a analizar
    ///
    /// # Retorna
    ///
    /// Score de spam entre 0.0 (no spam) y 1.0 (definitivamente spam)
    ///
    /// # Errores
    ///
    /// Retorna error si el documento no existe o hay problemas de base de datos
    pub async fn detect_spam(&self, document_id: &Uuid) -> Result<f32> {
        self.spam_detector
            .calculate_spam_score(document_id, &self.pool)
            .await
    }

    /// Detecta si dos documentos son duplicados
    ///
    /// # Parámetros
    ///
    /// - `content1`: Contenido del primer documento
    /// - `content2`: Contenido del segundo documento
    ///
    /// # Retorna
    ///
    /// `true` si los documentos se consideran duplicados
    pub fn are_duplicates(&self, content1: &str, content2: &str) -> bool {
        self.duplicate_detector.are_duplicates(content1, content2)
    }

    /// Calcula el score multi-señal para un documento
    ///
    /// Combina relevancia textual, autoridad de página y frescura temporal
    /// en un único score normalizado.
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
    pub fn calculate_multi_signal_score(
        &self,
        relevance: f32,
        authority: f32,
        freshness: f32,
    ) -> f32 {
        self.multi_signal.calculate(relevance, authority, freshness)
    }

    /// Obtiene referencia al calculador de PageRank
    pub fn pagerank_calculator(&self) -> &PageRankCalculator {
        &self.pagerank
    }

    /// Obtiene referencia al detector de spam
    pub fn spam_detector(&self) -> &SpamDetector {
        &self.spam_detector
    }

    /// Obtiene referencia al detector de duplicados
    pub fn duplicate_detector(&self) -> &DuplicateDetector {
        &self.duplicate_detector
    }

    /// Obtiene referencia al ranker multi-señal
    pub fn multi_signal_ranker(&self) -> &MultiSignalRanker {
        &self.multi_signal
    }
}
