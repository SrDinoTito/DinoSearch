use std::fmt;

/// Tipos de error específicos para DinoSearch
#[derive(Debug)]
pub enum DinoSearchError {
    /// Errores de red durante el crawling
    NetworkError {
        url: String,
        source: reqwest::Error,
    },
    /// Errores de parsing de HTML
    ParseError {
        url: String,
        message: String,
    },
    /// Errores de configuración
    ConfigError {
        field: String,
        message: String,
    },
    /// Error de configuración simple (string)
    Config(String),
    /// Errores de base de datos
    DatabaseError {
        operation: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// Errores de validación de URLs
    InvalidUrl {
        url: String,
        reason: String,
    },
    /// Errores de límites excedidos
    LimitExceeded {
        limit_type: String,
        current: usize,
        max: usize,
    },
    /// Errores de timeout
    TimeoutError {
        operation: String,
        timeout_seconds: u64,
    },
    /// Errores de I/O
    IoError(std::io::Error),
}

impl fmt::Display for DinoSearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DinoSearchError::NetworkError { url, source } => {
                write!(f, "Network error while fetching '{}': {}", url, source)
            }
            DinoSearchError::ParseError { url, message } => {
                write!(f, "Parse error for '{}': {}", url, message)
            }
            DinoSearchError::ConfigError { field, message } => {
                write!(f, "Configuration error in field '{}': {}", field, message)
            }
            DinoSearchError::Config(message) => {
                write!(f, "Configuration error: {}", message)
            }
            DinoSearchError::DatabaseError { operation, source } => {
                write!(f, "Database error during '{}': {}", operation, source)
            }
            DinoSearchError::InvalidUrl { url, reason } => {
                write!(f, "Invalid URL '{}': {}", url, reason)
            }
            DinoSearchError::LimitExceeded { limit_type, current, max } => {
                write!(f, "{} limit exceeded: {} > {}", limit_type, current, max)
            }
            DinoSearchError::TimeoutError { operation, timeout_seconds } => {
                write!(f, "Timeout during '{}' after {} seconds", operation, timeout_seconds)
            }
            DinoSearchError::IoError(err) => {
                write!(f, "I/O error: {}", err)
            }
        }
    }
}

impl std::error::Error for DinoSearchError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DinoSearchError::NetworkError { source, .. } => Some(source),
            DinoSearchError::DatabaseError { source, .. } => Some(source.as_ref()),
            DinoSearchError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

/// Conversión desde std::io::Error
impl From<std::io::Error> for DinoSearchError {
    fn from(err: std::io::Error) -> Self {
        DinoSearchError::IoError(err)
    }
}

/// Conversión desde sqlx::Error
impl From<sqlx::Error> for DinoSearchError {
    fn from(err: sqlx::Error) -> Self {
        DinoSearchError::DatabaseError {
            operation: "database_operation".to_string(),
            source: Box::new(err),
        }
    }
}

/// Conversión desde url::ParseError
impl From<url::ParseError> for DinoSearchError {
    fn from(err: url::ParseError) -> Self {
        DinoSearchError::InvalidUrl {
            url: String::new(),
            reason: err.to_string(),
        }
    }
}

/// Conversión desde tokio::task::JoinError
impl From<tokio::task::JoinError> for DinoSearchError {
    fn from(err: tokio::task::JoinError) -> Self {
        DinoSearchError::DatabaseError {
            operation: "task_join".to_string(),
            source: Box::new(err),
        }
    }
}

/// Tipo Result específico para DinoSearch
pub type Result<T> = std::result::Result<T, DinoSearchError>;

/// Contexto adicional para errores
pub trait ErrorContext<T> {
    fn with_url_context(self, url: &str) -> Result<T>;
    fn with_operation_context(self, operation: &str) -> Result<T>;
}

impl<T> ErrorContext<T> for std::result::Result<T, reqwest::Error> {
    fn with_url_context(self, url: &str) -> Result<T> {
        self.map_err(|e| DinoSearchError::NetworkError {
            url: url.to_string(),
            source: e,
        })
    }

    fn with_operation_context(self, operation: &str) -> Result<T> {
        self.map_err(|e| DinoSearchError::DatabaseError {
            operation: operation.to_string(),
            source: Box::new(e),
        })
    }
}

/// Macro para logging de errores con contexto
#[macro_export]
macro_rules! log_error {
    ($error:expr, $context:expr) => {
        tracing::error!(
            error = %$error,
            context = $context,
            "Operation failed"
        );
    };
    ($error:expr, $context:expr, $($field:tt)*) => {
        tracing::error!(
            error = %$error,
            context = $context,
            $($field)*,
            "Operation failed"
        );
    };
}

/// Macro para logging de warnings con contexto
#[macro_export]
macro_rules! log_warning {
    ($message:expr, $($field:tt)*) => {
        tracing::warn!(
            $($field)*,
            $message
        );
    };
}