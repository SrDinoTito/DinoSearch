//! # DinoSearch - Punto de Entrada
//!
//! Inicia el servidor API REST o el crawler según los argumentos.

mod request;
mod spider;
mod parser;
mod error;
mod config;
mod database;
mod analyzer;
mod indexer;
mod crawler;
mod ranking;
mod query;
mod api;

use std::sync::Arc;
use std::net::SocketAddr;
use error::Result;
use config::Config;
use database::create_pool;
use api::{create_router, AppState};
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    // Inicializar logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Cargar configuración
    let config = Config::from_env()?;
    info!("Configuración cargada correctamente");

    // Determinar modo de ejecución
    let mode = std::env::var("DINO_MODE").unwrap_or_else(|_| "api".to_string());

    match mode.as_str() {
        "api" => run_api_server(config).await,
        "crawler" => run_crawler(config).await,
        _ => {
            error!("Modo desconocido: {}. Use 'api' o 'crawler'", mode);
            Err(error::DinoSearchError::Config(format!(
                "Modo desconocido: {}", mode
            )))
        }
    }
}

/// Inicia el servidor API REST
async fn run_api_server(config: Config) -> Result<()> {
    info!("Iniciando servidor API REST");

    // Crear pool de conexiones
    let pool = create_pool(&config.database).await?;
    info!("Pool de conexiones a base de datos creado");

    // Crear estado de la aplicación
    let state = Arc::new(AppState::new(pool));

    // Crear router
    let app = create_router(state);

    // Configurar dirección del servidor
    let host = std::env::var("DINO_API_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = std::env::var("DINO_API_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .unwrap_or(3000);
    
    let addr = SocketAddr::new(host.parse().unwrap_or([0, 0, 0, 0].into()), port);

    info!("Servidor escuchando en http://{}", addr);
    info!("Documentación Swagger UI: http://{}/swagger-ui", addr);

    // Iniciar servidor
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// Ejecuta el crawler
async fn run_crawler(config: Config) -> Result<()> {
    info!("Iniciando crawler");

    // Crear pool de conexiones
    let pool = create_pool(&config.database).await?;
    info!("Pool de conexiones a base de datos creado");

    // Obtener URL inicial
    let start_url = std::env::var("DINO_START_URL")
        .unwrap_or_else(|_| "https://www.infobae.com".to_string());

    // Crear spider
    let mut spider = spider::Spiders::new(
        &start_url,
        config.spider.max_depth,
        config.spider.max_urls,
    );

    match spider.crawl().await {
        Ok(_) => {
            info!("Crawling completado exitosamente");
            spider.show_results();
            Ok(())
        }
        Err(e) => {
            error!("Crawling falló: {}", e);
            Err(e)
        }
    }
}
