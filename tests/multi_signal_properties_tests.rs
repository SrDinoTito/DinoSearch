//! # Tests de Propiedades para Ranking Multi-Señal
//!
//! **Feature: dino-search-mvp, Property 31: Ranking multi-señal**
//! **Valida: Requisitos 9.3**
//!
//! Estos tests verifican que el sistema de ranking multi-señal combine
//! correctamente relevancia, autoridad y frescura.

use dino_search::ranking::{MultiSignalConfig, MultiSignalRanker};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Propiedad: El score final debe estar entre 0.0 y 1.0**
    ///
    /// Para cualquier combinación válida de señales de entrada (0.0-1.0),
    /// el score final debe estar normalizado en el mismo rango.
    #[test]
    fn test_multi_signal_bounded(
        relevance in 0.0f32..=1.0,
        authority in 0.0f32..=1.0,
        freshness in 0.0f32..=1.0,
    ) {
        let ranker = MultiSignalRanker::new();
        let score = ranker.calculate(relevance, authority, freshness);
        
        prop_assert!(
            score >= 0.0 && score <= 1.0,
            "Score debe estar entre 0.0 y 1.0, pero es {}",
            score
        );
    }

    /// **Propiedad: Mayor relevancia produce mayor score (manteniendo otras señales constantes)**
    ///
    /// Si aumentamos la relevancia mientras mantenemos autoridad y frescura constantes,
    /// el score final debe aumentar.
    #[test]
    fn test_multi_signal_monotonic_relevance(
        authority in 0.0f32..=1.0,
        freshness in 0.0f32..=1.0,
    ) {
        let ranker = MultiSignalRanker::new();
        
        let score_low = ranker.calculate(0.3, authority, freshness);
        let score_high = ranker.calculate(0.9, authority, freshness);
        
        prop_assert!(
            score_high >= score_low,
            "Mayor relevancia debe producir mayor score: {} vs {}",
            score_high,
            score_low
        );
    }

    /// **Propiedad: Mayor autoridad produce mayor score (manteniendo otras señales constantes)**
    ///
    /// Si aumentamos la autoridad mientras mantenemos relevancia y frescura constantes,
    /// el score final debe aumentar.
    #[test]
    fn test_multi_signal_monotonic_authority(
        relevance in 0.0f32..=1.0,
        freshness in 0.0f32..=1.0,
    ) {
        let ranker = MultiSignalRanker::new();
        
        let score_low = ranker.calculate(relevance, 0.2, freshness);
        let score_high = ranker.calculate(relevance, 0.8, freshness);
        
        prop_assert!(
            score_high >= score_low,
            "Mayor autoridad debe producir mayor score: {} vs {}",
            score_high,
            score_low
        );
    }

    /// **Propiedad: Mayor frescura produce mayor score (manteniendo otras señales constantes)**
    ///
    /// Si aumentamos la frescura mientras mantenemos relevancia y autoridad constantes,
    /// el score final debe aumentar.
    #[test]
    fn test_multi_signal_monotonic_freshness(
        relevance in 0.0f32..=1.0,
        authority in 0.0f32..=1.0,
    ) {
        let ranker = MultiSignalRanker::new();
        
        let score_low = ranker.calculate(relevance, authority, 0.1);
        let score_high = ranker.calculate(relevance, authority, 0.9);
        
        prop_assert!(
            score_high >= score_low,
            "Mayor frescura debe producir mayor score: {} vs {}",
            score_high,
            score_low
        );
    }

    /// **Propiedad: El score de frescura debe decrecer monótonamente con la edad**
    ///
    /// Para cualquier edad de documento, un documento más antiguo debe tener
    /// un score de frescura menor o igual que uno más reciente.
    #[test]
    fn test_freshness_decay_monotonic(days in 0i64..=1000) {
        let ranker = MultiSignalRanker::new();
        
        let fresh_score = ranker.calculate_freshness_score(days);
        let old_score = ranker.calculate_freshness_score(days + 100);
        
        prop_assert!(
            fresh_score >= old_score,
            "Documentos más recientes deben tener mayor frescura: {} vs {}",
            fresh_score,
            old_score
        );
    }

    /// **Propiedad: El score de frescura debe estar entre 0.0 y 1.0**
    ///
    /// Para cualquier edad de documento, el score de frescura debe estar
    /// normalizado en el rango [0.0, 1.0].
    #[test]
    fn test_freshness_decay_bounded(days in 0i64..=10000) {
        let ranker = MultiSignalRanker::new();
        let score = ranker.calculate_freshness_score(days);
        
        prop_assert!(
            score >= 0.0 && score <= 1.0,
            "Score de frescura debe estar entre 0.0 y 1.0, pero es {}",
            score
        );
    }
}

#[test]
fn test_multi_signal_max_values() {
    //! **Propiedad: Valores máximos producen score máximo**
    //!
    //! Cuando todas las señales están en su valor máximo (1.0),
    //! el score final debe ser 1.0.
    
    let ranker = MultiSignalRanker::new();
    let score = ranker.calculate(1.0, 1.0, 1.0);
    
    assert!(
        (score - 1.0).abs() < 0.001,
        "Score con valores máximos debe ser 1.0, pero es {}",
        score
    );
}

#[test]
fn test_multi_signal_min_values() {
    //! **Propiedad: Valores mínimos producen score mínimo**
    //!
    //! Cuando todas las señales están en su valor mínimo (0.0),
    //! el score final debe ser 0.0.
    
    let ranker = MultiSignalRanker::new();
    let score = ranker.calculate(0.0, 0.0, 0.0);
    
    assert!(
        score.abs() < 0.001,
        "Score con valores mínimos debe ser 0.0, pero es {}",
        score
    );
}

#[test]
fn test_multi_signal_relevance_dominance() {
    //! **Propiedad: La relevancia tiene el mayor peso por defecto**
    //!
    //! Con la configuración por defecto (relevancia=0.5, autoridad=0.3, frescura=0.2),
    //! la relevancia debe tener el mayor impacto en el score final.
    
    let ranker = MultiSignalRanker::new();
    
    // Score con alta relevancia pero baja autoridad y frescura
    let score_high_relevance = ranker.calculate(1.0, 0.0, 0.0);
    
    // Score con baja relevancia pero alta autoridad
    let score_high_authority = ranker.calculate(0.0, 1.0, 0.0);
    
    // Score con baja relevancia pero alta frescura
    let score_high_freshness = ranker.calculate(0.0, 0.0, 1.0);
    
    // La relevancia debe tener mayor impacto que autoridad o frescura individualmente
    assert!(
        score_high_relevance > score_high_authority,
        "Alta relevancia ({}) debe superar a alta autoridad ({})",
        score_high_relevance,
        score_high_authority
    );
    
    assert!(
        score_high_relevance > score_high_freshness,
        "Alta relevancia ({}) debe superar a alta frescura ({})",
        score_high_relevance,
        score_high_freshness
    );
}

#[test]
fn test_freshness_half_life() {
    //! **Propiedad: El score de frescura debe ser ~0.5 en la vida media**
    //!
    //! Después de la vida media configurada (180 días por defecto),
    //! el score de frescura debe ser aproximadamente 0.5.
    
    let ranker = MultiSignalRanker::new();
    let half_life_days = 180;
    
    let score = ranker.calculate_freshness_score(half_life_days);
    
    assert!(
        (score - 0.5).abs() < 0.1,
        "Score en vida media debe ser ~0.5, pero es {}",
        score
    );
}

#[test]
fn test_freshness_very_recent() {
    //! **Propiedad: Documentos muy recientes deben tener frescura ~1.0**
    //!
    //! Documentos de 1 día de antigüedad deben tener un score de
    //! frescura muy cercano a 1.0.
    
    let ranker = MultiSignalRanker::new();
    let score = ranker.calculate_freshness_score(1);
    
    assert!(
        score > 0.99,
        "Documentos de 1 día deben tener frescura >0.99, pero es {}",
        score
    );
}

#[test]
fn test_freshness_very_old() {
    //! **Propiedad: Documentos muy antiguos deben tener frescura baja**
    //!
    //! Documentos de varios años de antigüedad deben tener un score
    //! de frescura muy bajo (pero no cero).
    
    let ranker = MultiSignalRanker::new();
    let score = ranker.calculate_freshness_score(365 * 3); // 3 años
    
    assert!(
        score < 0.1 && score > 0.0,
        "Documentos de 3 años deben tener frescura <0.1, pero es {}",
        score
    );
}

#[test]
fn test_custom_weights_validation() {
    //! **Propiedad: Los pesos personalizados deben sumar 1.0**
    //!
    //! La configuración debe validar que los pesos sumen aproximadamente 1.0.
    
    // Configuración válida
    let valid_config = MultiSignalConfig {
        relevance_weight: 0.4,
        authority_weight: 0.4,
        freshness_weight: 0.2,
        freshness_half_life_days: 180.0,
    };
    assert!(valid_config.validate().is_ok());
    
    // Configuración inválida (suma > 1.0)
    let invalid_config = MultiSignalConfig {
        relevance_weight: 0.5,
        authority_weight: 0.5,
        freshness_weight: 0.5,
        freshness_half_life_days: 180.0,
    };
    assert!(invalid_config.validate().is_err());
}

#[test]
fn test_custom_weights_effect() {
    //! **Propiedad: Cambiar los pesos debe cambiar el score final**
    //!
    //! Diferentes configuraciones de pesos deben producir diferentes
    //! scores finales para las mismas señales de entrada.
    
    // Configuración que favorece relevancia
    let config_relevance = MultiSignalConfig {
        relevance_weight: 0.7,
        authority_weight: 0.2,
        freshness_weight: 0.1,
        freshness_half_life_days: 180.0,
    };
    let ranker_relevance = MultiSignalRanker::with_config(config_relevance);
    
    // Configuración que favorece autoridad
    let config_authority = MultiSignalConfig {
        relevance_weight: 0.2,
        authority_weight: 0.7,
        freshness_weight: 0.1,
        freshness_half_life_days: 180.0,
    };
    let ranker_authority = MultiSignalRanker::with_config(config_authority);
    
    // Mismas señales de entrada
    let score_relevance = ranker_relevance.calculate(0.8, 0.3, 0.5);
    let score_authority = ranker_authority.calculate(0.8, 0.3, 0.5);
    
    // Los scores deben ser diferentes
    assert!(
        (score_relevance - score_authority).abs() > 0.01,
        "Diferentes pesos deben producir diferentes scores: {} vs {}",
        score_relevance,
        score_authority
    );
    
    // Con alta relevancia y baja autoridad, el ranker que favorece relevancia
    // debe producir un score mayor
    assert!(
        score_relevance > score_authority,
        "Ranker que favorece relevancia debe dar mayor score cuando relevancia > autoridad"
    );
}
