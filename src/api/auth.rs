//! # Módulo de Autenticación
//!
//! Implementa autenticación JWT para la API.

use axum::{
    extract::FromRequestParts,
    http::request::Parts,
    RequestPartsExt,
};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use chrono::{Duration, Utc};

use super::error::ApiError;

/// Secreto para firmar tokens (en producción usar variable de entorno)
const JWT_SECRET: &str = "dino_search_secret_key_change_in_production";

/// Duración del token en horas
const TOKEN_DURATION_HOURS: i64 = 24;

/// Claims del token JWT
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (username)
    pub sub: String,
    /// Rol del usuario
    pub role: String,
    /// Tiempo de expiración (timestamp)
    pub exp: i64,
    /// Tiempo de emisión (timestamp)
    pub iat: i64,
}

impl Claims {
    /// Crea nuevos claims para un usuario
    pub fn new(username: String, role: String) -> Self {
        let now = Utc::now();
        let exp = now + Duration::hours(TOKEN_DURATION_HOURS);
        
        Self {
            sub: username,
            role,
            exp: exp.timestamp(),
            iat: now.timestamp(),
        }
    }
}

/// Genera un token JWT para un usuario
pub fn generate_token(username: &str, role: &str) -> Result<String, ApiError> {
    let claims = Claims::new(username.to_string(), role.to_string());
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
    )
    .map_err(|e| {
        tracing::error!("Error generando token: {:?}", e);
        ApiError::internal("Error generando token de autenticación")
    })
}

/// Valida un token JWT y retorna los claims
pub fn validate_token(token: &str) -> Result<Claims, ApiError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(JWT_SECRET.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| {
        tracing::warn!("Token inválido: {:?}", e);
        ApiError::unauthorized("Token inválido o expirado")
    })
}

/// Extractor de usuario autenticado desde el request
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub username: String,
    pub role: String,
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extraer el header Authorization
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| ApiError::unauthorized("Token de autorización requerido"))?;

        // Validar el token
        let claims = validate_token(bearer.token())?;

        Ok(AuthUser {
            username: claims.sub,
            role: claims.role,
        })
    }
}

/// Verifica credenciales de usuario (simplificado para MVP)
/// En producción, esto debería consultar la base de datos
pub fn verify_credentials(username: &str, password: &str) -> bool {
    // Usuario admin por defecto para desarrollo
    // TODO: Implementar verificación real contra base de datos
    username == "admin" && password == "dinosearch2024"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_validate_token() {
        let token = generate_token("test_user", "admin").unwrap();
        let claims = validate_token(&token).unwrap();
        
        assert_eq!(claims.sub, "test_user");
        assert_eq!(claims.role, "admin");
    }

    #[test]
    fn test_invalid_token() {
        let result = validate_token("invalid_token");
        assert!(result.is_err());
    }
}
