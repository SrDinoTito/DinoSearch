use serde::{Deserialize, Serialize};
use std::env;
use crate::error::{DinoSearchError, Result};

/// Configuración principal de la aplicación
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub spider: SpiderConfig,
    pub server: ServerConfig,
}

/// Configuración de la base de datos
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u64,
}

/// Configuración del spider/crawler
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SpiderConfig {
    #[serde(default = "default_max_depth")]
    pub max_depth: usize,
    pub max_urls: Option<usize>,
    #[serde(default = "default_delay_ms")]
    pub delay_ms: u64,
    #[serde(default = "default_user_agent")]
    pub user_agent: String,
    #[serde(default = "default_respect_robots")]
    pub respect_robots_txt: bool,
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u64,
}

/// Configuración del servidor
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_workers")]
    pub workers: usize,
}

impl Config {
    /// Carga la configuración desde variables de entorno y valores por defecto
    pub fn from_env() -> Result<Self> {
        let database = DatabaseConfig::from_env()?;
        let spider = SpiderConfig::from_env()?;
        let server = ServerConfig::from_env()?;

        let config = Config {
            database,
            spider,
            server,
        };

        config.validate()?;
        Ok(config)
    }

    /// Valida que la configuración sea correcta
    pub fn validate(&self) -> Result<()> {
        // Validar configuración de base de datos
        if self.database.host.is_empty() {
            return Err(DinoSearchError::ConfigError {
                field: "database.host".to_string(),
                message: "Database host cannot be empty".to_string(),
            });
        }

        if self.database.port == 0 {
            return Err(DinoSearchError::ConfigError {
                field: "database.port".to_string(),
                message: "Database port must be greater than 0".to_string(),
            });
        }

        if self.database.database.is_empty() {
            return Err(DinoSearchError::ConfigError {
                field: "database.database".to_string(),
                message: "Database name cannot be empty".to_string(),
            });
        }

        if self.database.max_connections == 0 {
            return Err(DinoSearchError::ConfigError {
                field: "database.max_connections".to_string(),
                message: "Max connections must be greater than 0".to_string(),
            });
        }

        // Validar configuración del spider
        if self.spider.max_depth == 0 {
            return Err(DinoSearchError::ConfigError {
                field: "spider.max_depth".to_string(),
                message: "Max depth must be greater than 0".to_string(),
            });
        }

        if self.spider.user_agent.is_empty() {
            return Err(DinoSearchError::ConfigError {
                field: "spider.user_agent".to_string(),
                message: "User agent cannot be empty".to_string(),
            });
        }

        // Validar configuración del servidor
        if self.server.host.is_empty() {
            return Err(DinoSearchError::ConfigError {
                field: "server.host".to_string(),
                message: "Server host cannot be empty".to_string(),
            });
        }

        if self.server.port == 0 {
            return Err(DinoSearchError::ConfigError {
                field: "server.port".to_string(),
                message: "Server port must be greater than 0".to_string(),
            });
        }

        if self.server.workers == 0 {
            return Err(DinoSearchError::ConfigError {
                field: "server.workers".to_string(),
                message: "Number of workers must be greater than 0".to_string(),
            });
        }

        Ok(())
    }
}

impl DatabaseConfig {
    pub fn from_env() -> Result<Self> {
        Ok(DatabaseConfig {
            host: env::var("DINO_DB_HOST").unwrap_or_else(|_| "localhost".to_string()),
            port: env::var("DINO_DB_PORT")
                .unwrap_or_else(|_| "5432".to_string())
                .parse()
                .map_err(|_| DinoSearchError::ConfigError {
                    field: "DINO_DB_PORT".to_string(),
                    message: "Invalid port number".to_string(),
                })?,
            database: env::var("DINO_DB_NAME").unwrap_or_else(|_| "dinosearch".to_string()),
            username: env::var("DINO_DB_USER").unwrap_or_else(|_| "dinouser".to_string()),
            password: env::var("DINO_DB_PASSWORD").map_err(|_| DinoSearchError::ConfigError {
                field: "DINO_DB_PASSWORD".to_string(),
                message: "Database password is required".to_string(),
            })?,
            max_connections: env::var("DINO_DB_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            timeout_seconds: env::var("DINO_DB_TIMEOUT_SECONDS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
        })
    }

    /// Construye la URL de conexión a la base de datos
    pub fn connection_url(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database
        )
    }
}

impl SpiderConfig {
    pub fn from_env() -> Result<Self> {
        let max_urls = env::var("DINO_SPIDER_MAX_URLS")
            .ok()
            .and_then(|s| s.parse().ok());

        Ok(SpiderConfig {
            max_depth: env::var("DINO_SPIDER_MAX_DEPTH")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            max_urls,
            delay_ms: env::var("DINO_SPIDER_DELAY_MS")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .unwrap_or(1000),
            user_agent: env::var("DINO_SPIDER_USER_AGENT")
                .unwrap_or_else(|_| "DinoSearch/1.0".to_string()),
            respect_robots_txt: env::var("DINO_SPIDER_RESPECT_ROBOTS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            timeout_seconds: env::var("DINO_SPIDER_TIMEOUT_SECONDS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
        })
    }
}

impl ServerConfig {
    pub fn from_env() -> Result<Self> {
        Ok(ServerConfig {
            host: env::var("DINO_SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("DINO_SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .map_err(|_| DinoSearchError::ConfigError {
                    field: "DINO_SERVER_PORT".to_string(),
                    message: "Invalid port number".to_string(),
                })?,
            workers: env::var("DINO_SERVER_WORKERS")
                .unwrap_or_else(|_| "4".to_string())
                .parse()
                .unwrap_or(4),
        })
    }
}

// Funciones de valores por defecto
fn default_max_connections() -> u32 { 10 }
fn default_timeout_seconds() -> u64 { 30 }
fn default_max_depth() -> usize { 3 }
fn default_delay_ms() -> u64 { 1000 }
fn default_user_agent() -> String { "DinoSearch/1.0".to_string() }
fn default_respect_robots() -> bool { true }
fn default_host() -> String { "0.0.0.0".to_string() }
fn default_port() -> u16 { 8080 }
fn default_workers() -> usize { 4 }

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_config_validation() {
        let mut config = Config {
            database: DatabaseConfig {
                host: "localhost".to_string(),
                port: 5432,
                database: "test".to_string(),
                username: "user".to_string(),
                password: "pass".to_string(),
                max_connections: 10,
                timeout_seconds: 30,
            },
            spider: SpiderConfig {
                max_depth: 3,
                max_urls: Some(100),
                delay_ms: 1000,
                user_agent: "DinoSearch/1.0".to_string(),
                respect_robots_txt: true,
                timeout_seconds: 30,
            },
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 8080,
                workers: 4,
            },
        };

        // Valid config should pass
        assert!(config.validate().is_ok());

        // Invalid max_depth should fail
        config.spider.max_depth = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_database_connection_url() {
        let db_config = DatabaseConfig {
            host: "localhost".to_string(),
            port: 5432,
            database: "testdb".to_string(),
            username: "testuser".to_string(),
            password: "testpass".to_string(),
            max_connections: 10,
            timeout_seconds: 30,
        };

        let expected = "postgresql://testuser:testpass@localhost:5432/testdb";
        assert_eq!(db_config.connection_url(), expected);
    }
}