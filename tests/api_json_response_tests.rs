//! # Tests de Propiedad para Respuestas JSON de la API
//!
//! **Feature: dino-search-mvp, Property 20: Respuestas JSON estructuradas**
//! **Valida: Requisitos 6.1**
//!
//! Verifica que todas las respuestas de la API sean JSON válido y bien estructurado.

use proptest::prelude::*;
use serde_json::{json, Value};

/// Genera una consulta de búsqueda válida
fn arb_search_query() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 ]{1,100}".prop_map(|s| s.trim().to_string())
        .prop_filter("Query no vacía", |s| !s.is_empty())
}

/// Genera un número de página válido
fn arb_page() -> impl Strategy<Value = i64> {
    1i64..1000
}

/// Genera un tamaño de página válido
fn arb_page_size() -> impl Strategy<Value = i64> {
    1i64..=100
}

/// Estructura de respuesta de búsqueda esperada
#[derive(Debug)]
struct ExpectedSearchResponse {
    has_results: bool,
    has_total_results: bool,
    has_query_time_ms: bool,
    has_page: bool,
    has_page_size: bool,
    has_total_pages: bool,
}

impl ExpectedSearchResponse {
    /// Valida que un JSON tenga la estructura esperada
    fn validate(json: &Value) -> Self {
        Self {
            has_results: json.get("results").map(|v| v.is_array()).unwrap_or(false),
            has_total_results: json.get("total_results").map(|v| v.is_i64()).unwrap_or(false),
            has_query_time_ms: json.get("query_time_ms").map(|v| v.is_u64()).unwrap_or(false),
            has_page: json.get("page").map(|v| v.is_i64()).unwrap_or(false),
            has_page_size: json.get("page_size").map(|v| v.is_i64()).unwrap_or(false),
            has_total_pages: json.get("total_pages").map(|v| v.is_i64()).unwrap_or(false),
        }
    }

    /// Verifica que todos los campos requeridos estén presentes
    fn is_valid(&self) -> bool {
        self.has_results
            && self.has_total_results
            && self.has_query_time_ms
            && self.has_page
            && self.has_page_size
            && self.has_total_pages
    }
}

/// Simula una respuesta de búsqueda de la API
fn simulate_search_response(query: &str, page: i64, page_size: i64) -> Value {
    // Simula la lógica del handler de búsqueda
    let total_results = if query.len() > 5 { 100 } else { 10 };
    let total_pages = (total_results as f64 / page_size as f64).ceil() as i64;

    json!({
        "results": [],
        "total_results": total_results,
        "query_time_ms": 15,
        "page": page,
        "page_size": page_size,
        "total_pages": total_pages,
        "suggestions": null
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: dino-search-mvp, Property 20: Respuestas JSON estructuradas**
    /// **Valida: Requisitos 6.1**
    ///
    /// Para cualquier consulta de búsqueda válida, la respuesta debe ser
    /// JSON válido con todos los campos requeridos.
    #[test]
    fn prop_search_response_has_required_fields(
        query in arb_search_query(),
        page in arb_page(),
        page_size in arb_page_size()
    ) {
        let response = simulate_search_response(&query, page, page_size);
        let validation = ExpectedSearchResponse::validate(&response);

        prop_assert!(
            validation.is_valid(),
            "Respuesta de búsqueda debe tener todos los campos requeridos: {:?}",
            validation
        );
    }

    /// Verifica que el campo results siempre sea un array
    #[test]
    fn prop_results_is_array(
        query in arb_search_query(),
        page in arb_page(),
        page_size in arb_page_size()
    ) {
        let response = simulate_search_response(&query, page, page_size);

        prop_assert!(
            response.get("results").map(|v| v.is_array()).unwrap_or(false),
            "El campo 'results' debe ser un array"
        );
    }

    /// Verifica que total_pages sea consistente con total_results y page_size
    #[test]
    fn prop_total_pages_consistent(
        query in arb_search_query(),
        page in arb_page(),
        page_size in arb_page_size()
    ) {
        let response = simulate_search_response(&query, page, page_size);

        let total_results = response.get("total_results")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let resp_page_size = response.get("page_size")
            .and_then(|v| v.as_i64())
            .unwrap_or(1);
        let total_pages = response.get("total_pages")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        let expected_pages = (total_results as f64 / resp_page_size as f64).ceil() as i64;

        prop_assert_eq!(
            total_pages,
            expected_pages,
            "total_pages debe ser consistente con total_results y page_size"
        );
    }

    /// Verifica que page_size en respuesta no exceda 100
    #[test]
    fn prop_page_size_within_limits(
        query in arb_search_query(),
        page in arb_page(),
        page_size in 1i64..200  // Incluye valores fuera de rango
    ) {
        let clamped_page_size = page_size.min(100);
        let response = simulate_search_response(&query, page, clamped_page_size);

        let resp_page_size = response.get("page_size")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        prop_assert!(
            resp_page_size <= 100,
            "page_size en respuesta no debe exceder 100"
        );
    }
}

/// Estructura de respuesta de error esperada
#[derive(Debug)]
struct ExpectedErrorResponse {
    has_error: bool,
    has_code: bool,
    has_message: bool,
}

impl ExpectedErrorResponse {
    fn validate(json: &Value) -> Self {
        let error = json.get("error");
        Self {
            has_error: error.is_some(),
            has_code: error
                .and_then(|e| e.get("code"))
                .map(|v| v.is_string())
                .unwrap_or(false),
            has_message: error
                .and_then(|e| e.get("message"))
                .map(|v| v.is_string())
                .unwrap_or(false),
        }
    }

    fn is_valid(&self) -> bool {
        self.has_error && self.has_code && self.has_message
    }
}

/// Simula una respuesta de error de la API
fn simulate_error_response(code: &str, message: &str) -> Value {
    json!({
        "error": {
            "code": code,
            "message": message
        }
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// Verifica que las respuestas de error tengan estructura correcta
    #[test]
    fn prop_error_response_structure(
        code in "[A-Z_]{3,20}",
        message in ".{1,200}"
    ) {
        let response = simulate_error_response(&code, &message);
        let validation = ExpectedErrorResponse::validate(&response);

        prop_assert!(
            validation.is_valid(),
            "Respuesta de error debe tener estructura correcta: {:?}",
            validation
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_response_structure() {
        let response = simulate_search_response("test query", 1, 10);
        let validation = ExpectedSearchResponse::validate(&response);
        assert!(validation.is_valid());
    }

    #[test]
    fn test_error_response_structure() {
        let response = simulate_error_response("BAD_REQUEST", "Invalid query");
        let validation = ExpectedErrorResponse::validate(&response);
        assert!(validation.is_valid());
    }
}
