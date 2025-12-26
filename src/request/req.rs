use crate::error::{DinoSearchError, Result};
use tracing::{debug, error, instrument};

/// Hace una petición HTTP GET y devuelve el HTML en forma de String.
///
/// # Parámetros:
/// - `url`: dirección web a la que hacer la petición.
///
/// # Retorna:
/// - `Ok(String)` con el HTML si fue exitoso.
/// - `Err(DinoSearchError)` si hubo un fallo en la red o la respuesta.
#[instrument]
pub async fn fetch_url(url: &str) -> Result<String> {
    debug!(url = %url, "Fetching URL");
    
    let response = reqwest::get(url)
        .await
        .map_err(|e| DinoSearchError::NetworkError {
            url: url.to_string(),
            source: e,
        })?;
    
    let status = response.status();
    if !status.is_success() {
        error!(url = %url, status = %status, "HTTP request failed");
        return Err(DinoSearchError::ParseError {
            url: url.to_string(),
            message: format!("HTTP request failed with status: {}", status),
        });
    }
    
    let body = response
        .text()
        .await
        .map_err(|e| DinoSearchError::NetworkError {
            url: url.to_string(),
            source: e,
        })?;
    
    debug!(
        url = %url,
        status = %status,
        content_length = body.len(),
        "Successfully fetched URL"
    );
    
    Ok(body)
}