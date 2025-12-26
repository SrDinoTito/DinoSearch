//! # Tests de Propiedad para Métricas de Rendimiento
//!
//! **Feature: dino-search-mvp, Property 21: Métricas de rendimiento**
//! **Valida: Requisitos 6.3**
//!
//! Verifica que las métricas de rendimiento se generen en formato consistente.

use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Estructura de métricas del sistema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsResponse {
    pub total_documents: i64,
    pub total_terms: i64,
    pub total_domains: i64,
    pub queries_last_hour: i64,
    pub avg_latency_ms: f64,
    pub memory_usage_bytes: u64,
    pub timestamp: DateTime<Utc>,
}

impl MetricsResponse {
    /// Crea métricas con valores dados
    pub fn new(
        total_documents: i64,
        total_terms: i64,
        total_domains: i64,
        queries_last_hour: i64,
        avg_latency_ms: f64,
        memory_usage_bytes: u64,
    ) -> Self {
        Self {
            total_documents,
            total_terms,
            total_domains,
            queries_last_hour,
            avg_latency_ms,
            memory_usage_bytes,
            timestamp: Utc::now(),
        }
    }

    /// Valida que las métricas sean consistentes
    pub fn is_valid(&self) -> bool {
        self.total_documents >= 0
            && self.total_terms >= 0
            && self.total_domains >= 0
            && self.queries_last_hour >= 0
            && self.avg_latency_ms >= 0.0
            && !self.avg_latency_ms.is_nan()
    }

    /// Serializa a JSON
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap()
    }
}

/// Genera valores de métricas válidos
fn arb_total_documents() -> impl Strategy<Value = i64> {
    0i64..10_000_000
}

fn arb_total_terms() -> impl Strategy<Value = i64> {
    0i64..100_000_000
}

fn arb_total_domains() -> impl Strategy<Value = i64> {
    0i64..1_000_000
}

fn arb_queries_last_hour() -> impl Strategy<Value = i64> {
    0i64..100_000
}

fn arb_avg_latency_ms() -> impl Strategy<Value = f64> {
    0.0f64..10000.0
}

fn arb_memory_usage_bytes() -> impl Strategy<Value = u64> {
    0u64..16_000_000_000 // Hasta 16GB
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: dino-search-mvp, Property 21: Métricas de rendimiento**
    /// **Valida: Requisitos 6.3**
    ///
    /// Para cualquier conjunto de métricas válidas, la respuesta debe
    /// serializarse correctamente a JSON con formato consistente.
    #[test]
    fn prop_metrics_serialize_to_valid_json(
        total_documents in arb_total_documents(),
        total_terms in arb_total_terms(),
        total_domains in arb_total_domains(),
        queries_last_hour in arb_queries_last_hour(),
        avg_latency_ms in arb_avg_latency_ms(),
        memory_usage_bytes in arb_memory_usage_bytes()
    ) {
        let metrics = MetricsResponse::new(
            total_documents,
            total_terms,
            total_domains,
            queries_last_hour,
            avg_latency_ms,
            memory_usage_bytes,
        );

        // Debe ser válido
        prop_assert!(metrics.is_valid(), "Métricas deben ser válidas");

        // Debe serializar a JSON
        let json = metrics.to_json();
        prop_assert!(json.is_object(), "Métricas deben serializar a objeto JSON");

        // Debe tener todos los campos requeridos
        prop_assert!(json.get("total_documents").is_some());
        prop_assert!(json.get("total_terms").is_some());
        prop_assert!(json.get("total_domains").is_some());
        prop_assert!(json.get("queries_last_hour").is_some());
        prop_assert!(json.get("avg_latency_ms").is_some());
        prop_assert!(json.get("memory_usage_bytes").is_some());
        prop_assert!(json.get("timestamp").is_some());
    }

    /// Verifica que las métricas se deserialicen correctamente (round-trip)
    #[test]
    fn prop_metrics_roundtrip(
        total_documents in arb_total_documents(),
        total_terms in arb_total_terms(),
        total_domains in arb_total_domains(),
        queries_last_hour in arb_queries_last_hour(),
        avg_latency_ms in arb_avg_latency_ms(),
        memory_usage_bytes in arb_memory_usage_bytes()
    ) {
        let original = MetricsResponse::new(
            total_documents,
            total_terms,
            total_domains,
            queries_last_hour,
            avg_latency_ms,
            memory_usage_bytes,
        );

        // Serializar
        let json_str = serde_json::to_string(&original).unwrap();

        // Deserializar
        let restored: MetricsResponse = serde_json::from_str(&json_str).unwrap();

        // Verificar que los valores se preserven
        prop_assert_eq!(original.total_documents, restored.total_documents);
        prop_assert_eq!(original.total_terms, restored.total_terms);
        prop_assert_eq!(original.total_domains, restored.total_domains);
        prop_assert_eq!(original.queries_last_hour, restored.queries_last_hour);
        prop_assert_eq!(original.memory_usage_bytes, restored.memory_usage_bytes);

        // Para floats, comparar con tolerancia
        let latency_diff = (original.avg_latency_ms - restored.avg_latency_ms).abs();
        prop_assert!(latency_diff < 0.001, "Latencia debe preservarse en round-trip");
    }

    /// Verifica que valores negativos sean rechazados
    #[test]
    fn prop_negative_values_invalid(
        total_documents in -1000i64..0,
        total_terms in arb_total_terms(),
        total_domains in arb_total_domains(),
        queries_last_hour in arb_queries_last_hour(),
        avg_latency_ms in arb_avg_latency_ms(),
        memory_usage_bytes in arb_memory_usage_bytes()
    ) {
        let metrics = MetricsResponse::new(
            total_documents,
            total_terms,
            total_domains,
            queries_last_hour,
            avg_latency_ms,
            memory_usage_bytes,
        );

        prop_assert!(
            !metrics.is_valid(),
            "Métricas con valores negativos deben ser inválidas"
        );
    }

    /// Verifica que NaN en latencia sea inválido
    #[test]
    fn prop_nan_latency_invalid(
        total_documents in arb_total_documents(),
        total_terms in arb_total_terms(),
        total_domains in arb_total_domains(),
        queries_last_hour in arb_queries_last_hour(),
        memory_usage_bytes in arb_memory_usage_bytes()
    ) {
        let metrics = MetricsResponse::new(
            total_documents,
            total_terms,
            total_domains,
            queries_last_hour,
            f64::NAN,
            memory_usage_bytes,
        );

        prop_assert!(
            !metrics.is_valid(),
            "Métricas con NaN en latencia deben ser inválidas"
        );
    }
}

/// Estructura para métricas de operación individual
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationMetric {
    pub operation_name: String,
    pub duration_ms: u64,
    pub success: bool,
    pub timestamp: DateTime<Utc>,
}

impl OperationMetric {
    pub fn new(operation_name: String, duration_ms: u64, success: bool) -> Self {
        Self {
            operation_name,
            duration_ms,
            success,
            timestamp: Utc::now(),
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// Verifica que métricas de operación se serialicen correctamente
    #[test]
    fn prop_operation_metric_serialization(
        operation_name in "[a-z_]{3,30}",
        duration_ms in 0u64..60000,
        success in proptest::bool::ANY
    ) {
        let metric = OperationMetric::new(operation_name.clone(), duration_ms, success);

        let json = serde_json::to_value(&metric).unwrap();

        prop_assert_eq!(
            json.get("operation_name").and_then(|v| v.as_str()),
            Some(operation_name.as_str())
        );
        prop_assert_eq!(
            json.get("duration_ms").and_then(|v| v.as_u64()),
            Some(duration_ms)
        );
        prop_assert_eq!(
            json.get("success").and_then(|v| v.as_bool()),
            Some(success)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_valid() {
        let metrics = MetricsResponse::new(100, 1000, 50, 25, 15.5, 1024 * 1024);
        assert!(metrics.is_valid());
    }

    #[test]
    fn test_metrics_invalid_negative() {
        let metrics = MetricsResponse::new(-1, 1000, 50, 25, 15.5, 1024 * 1024);
        assert!(!metrics.is_valid());
    }

    #[test]
    fn test_metrics_json_structure() {
        let metrics = MetricsResponse::new(100, 1000, 50, 25, 15.5, 1024 * 1024);
        let json = metrics.to_json();

        assert!(json.get("total_documents").is_some());
        assert!(json.get("timestamp").is_some());
    }
}
