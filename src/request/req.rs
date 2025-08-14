use reqwest;

/// Hace una petición HTTP GET y devuelve el HTML en forma de String.
///
/// # Parámetros:
/// - `url`: dirección web a la que hacer la petición.
///
/// # Retorna:
/// - `Ok(String)` con el HTML si fue exitoso.
/// - `Err(reqwest::Error)` si hubo un fallo en la red o la respuesta.
pub async fn fetch_url(url: &str) -> Result<String, reqwest::Error> {
    let body = reqwest::get(url).await?.text().await?;
    Ok(body)
}