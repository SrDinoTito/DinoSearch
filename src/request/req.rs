use reqwest;

// Funcion para hacer peticiones HTTP.
pub async fn fetch_url(url: &str) -> Result<String, reqwest::Error>{
    let body = reqwest::get(url).await?.text().await?;
    Ok(body)
}