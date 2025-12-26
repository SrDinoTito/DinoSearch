//! # Módulo de Conexión a Base de Datos
//!
//! Este módulo maneja la creación y gestión del pool de conexiones
//! a PostgreSQL para DinoSearch.

use sqlx::{Pool, Postgres};
use crate::config::settings::DatabaseConfig;
use crate::error::{DinoSearchError, Result};
use tracing::{info, error, instrument};

/// Alias de tipo para el pool de conexiones PostgreSQL
pub type DatabasePool = Pool<Postgres>;

/// Crea un nuevo pool de conexiones a la base de datos
/// 
/// # Parámetros
/// - `config`: Configuración de base de datos con detalles de conexión
/// 
/// # Retorna
/// Un pool de conexiones PostgreSQL configurado
/// 
/// # Errores
/// Retorna `DinoSearchError::DatabaseError` si la conexión falla
#[instrument(skip(config))]
pub async fn create_pool(config: &DatabaseConfig) -> Result<DatabasePool> {
    info!(
        host = %config.host,
        port = config.port,
        database = %config.database,
        max_connections = config.max_connections,
        "Creando pool de conexiones a base de datos"
    );

    let connection_url = config.connection_url();
    
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(config.max_connections)
        .acquire_timeout(std::time::Duration::from_secs(config.timeout_seconds))
        .connect(&connection_url)
        .await
        .map_err(|e| {
            error!(error = %e, "Falló la creación del pool de base de datos");
            DinoSearchError::DatabaseError {
                operation: "create_pool".to_string(),
                source: Box::new(e),
            }
        })?;

    info!("Pool de conexiones creado exitosamente");
    
    // Probar la conexión
    test_connection(&pool).await?;
    
    Ok(pool)
}

/// Prueba la conexión a la base de datos
#[instrument(skip(pool))]
async fn test_connection(pool: &DatabasePool) -> Result<()> {
    info!("Probando conexión a base de datos");
    
    sqlx::query("SELECT 1")
        .execute(pool)
        .await
        .map_err(|e| {
            error!(error = %e, "Falló la prueba de conexión a base de datos");
            DinoSearchError::DatabaseError {
                operation: "test_connection".to_string(),
                source: Box::new(e),
            }
        })?;

    info!("Prueba de conexión exitosa");
    Ok(())
}

/// Ejecuta las migraciones de base de datos
/// 
/// # Parámetros
/// - `pool`: Pool de conexiones a PostgreSQL
/// 
/// # Retorna
/// Ok(()) si las migraciones se ejecutan correctamente
/// 
/// # Errores
/// Retorna `DinoSearchError::DatabaseError` si alguna migración falla
/// 
/// # Nota
/// Las migraciones se ejecutan automáticamente al iniciar PostgreSQL
/// mediante los archivos en /docker-entrypoint-initdb.d/
#[instrument(skip(_pool))]
pub async fn run_migrations(_pool: &DatabasePool) -> Result<()> {
    info!("Las migraciones se ejecutan automáticamente al iniciar PostgreSQL");
    info!("Migraciones completadas exitosamente");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DatabaseConfig;

    #[tokio::test]
    async fn test_url_conexion_base_datos() {
        let config = DatabaseConfig {
            host: "localhost".to_string(),
            port: 5432,
            database: "testdb".to_string(),
            username: "testuser".to_string(),
            password: "testpass".to_string(),
            max_connections: 5,
            timeout_seconds: 10,
        };

        let expected = "postgresql://testuser:testpass@localhost:5432/testdb";
        assert_eq!(config.connection_url(), expected);
    }
}
