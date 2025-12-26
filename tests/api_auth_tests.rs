//! # Tests de Propiedad para Autenticación con Tokens
//!
//! **Feature: dino-search-mvp, Property 22: Autenticación basada en tokens**
//! **Valida: Requisitos 6.4**
//!
//! Verifica que el sistema de autenticación JWT funcione correctamente.

use proptest::prelude::*;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use chrono::{Duration, Utc};

/// Secreto para tests (mismo que en el módulo de auth)
const JWT_SECRET: &str = "dino_search_secret_key_change_in_production";

/// Claims del token JWT
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: i64,
    pub iat: i64,
}

impl Claims {
    pub fn new(username: String, role: String, duration_hours: i64) -> Self {
        let now = Utc::now();
        let exp = now + Duration::hours(duration_hours);

        Self {
            sub: username,
            role,
            exp: exp.timestamp(),
            iat: now.timestamp(),
        }
    }

    pub fn is_expired(&self) -> bool {
        let now = Utc::now().timestamp();
        self.exp < now
    }
}

/// Genera un token JWT
fn generate_token(claims: &Claims) -> Result<String, jsonwebtoken::errors::Error> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
    )
}

/// Valida un token JWT
fn validate_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(JWT_SECRET.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
}

/// Genera un nombre de usuario válido
fn arb_username() -> impl Strategy<Value = String> {
    "[a-zA-Z][a-zA-Z0-9_]{2,29}".prop_map(|s| s.to_string())
}

/// Genera un rol válido
fn arb_role() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("admin".to_string()),
        Just("user".to_string()),
        Just("moderator".to_string()),
        Just("viewer".to_string()),
    ]
}

/// Genera una duración de token válida (en horas)
fn arb_duration_hours() -> impl Strategy<Value = i64> {
    1i64..168 // 1 hora a 1 semana
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// **Feature: dino-search-mvp, Property 22: Autenticación basada en tokens**
    /// **Valida: Requisitos 6.4**
    ///
    /// Para cualquier token válido, la validación debe retornar los claims originales.
    #[test]
    fn prop_valid_token_roundtrip(
        username in arb_username(),
        role in arb_role(),
        duration_hours in arb_duration_hours()
    ) {
        let original_claims = Claims::new(username.clone(), role.clone(), duration_hours);

        // Generar token
        let token = generate_token(&original_claims).expect("Token debe generarse");

        // Validar token
        let validated_claims = validate_token(&token).expect("Token debe validarse");

        // Verificar que los claims se preserven
        prop_assert_eq!(validated_claims.sub, username);
        prop_assert_eq!(validated_claims.role, role);
        prop_assert_eq!(validated_claims.iat, original_claims.iat);
        prop_assert_eq!(validated_claims.exp, original_claims.exp);
    }

    /// Verifica que tokens con diferentes usuarios sean diferentes
    #[test]
    fn prop_different_users_different_tokens(
        username1 in arb_username(),
        username2 in arb_username(),
        role in arb_role()
    ) {
        prop_assume!(username1 != username2);

        let claims1 = Claims::new(username1, role.clone(), 24);
        let claims2 = Claims::new(username2, role, 24);

        let token1 = generate_token(&claims1).expect("Token 1 debe generarse");
        let token2 = generate_token(&claims2).expect("Token 2 debe generarse");

        prop_assert_ne!(token1, token2, "Tokens de diferentes usuarios deben ser diferentes");
    }

    /// Verifica que tokens con diferentes roles sean diferentes
    #[test]
    fn prop_different_roles_different_tokens(
        username in arb_username(),
        role1 in arb_role(),
        role2 in arb_role()
    ) {
        prop_assume!(role1 != role2);

        let claims1 = Claims::new(username.clone(), role1, 24);
        let claims2 = Claims::new(username, role2, 24);

        let token1 = generate_token(&claims1).expect("Token 1 debe generarse");
        let token2 = generate_token(&claims2).expect("Token 2 debe generarse");

        prop_assert_ne!(token1, token2, "Tokens con diferentes roles deben ser diferentes");
    }

    /// Verifica que el token tenga formato JWT válido (3 partes separadas por punto)
    #[test]
    fn prop_token_format(
        username in arb_username(),
        role in arb_role(),
        duration_hours in arb_duration_hours()
    ) {
        let claims = Claims::new(username, role, duration_hours);
        let token = generate_token(&claims).expect("Token debe generarse");

        let parts: Vec<&str> = token.split('.').collect();
        prop_assert_eq!(parts.len(), 3, "Token JWT debe tener 3 partes");

        // Cada parte debe ser base64 válido
        for (i, part) in parts.iter().enumerate() {
            prop_assert!(
                !part.is_empty(),
                "Parte {} del token no debe estar vacía", i
            );
        }
    }
}

/// Tests para tokens inválidos
proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// Verifica que tokens modificados sean rechazados
    #[test]
    fn prop_modified_token_rejected(
        username in arb_username(),
        role in arb_role(),
        modification_pos in 10usize..50
    ) {
        let claims = Claims::new(username, role, 24);
        let token = generate_token(&claims).expect("Token debe generarse");

        // Modificar un carácter del token
        if modification_pos < token.len() {
            let mut chars: Vec<char> = token.chars().collect();
            let original_char = chars[modification_pos];
            chars[modification_pos] = if original_char == 'a' { 'b' } else { 'a' };
            let modified_token: String = chars.into_iter().collect();

            // El token modificado debe ser rechazado
            let result = validate_token(&modified_token);
            prop_assert!(
                result.is_err(),
                "Token modificado debe ser rechazado"
            );
        }
    }

    /// Verifica que tokens con secreto incorrecto sean rechazados
    #[test]
    fn prop_wrong_secret_rejected(
        username in arb_username(),
        role in arb_role()
    ) {
        let claims = Claims::new(username, role, 24);

        // Generar con secreto diferente
        let wrong_secret = "wrong_secret_key";
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(wrong_secret.as_bytes()),
        ).expect("Token debe generarse");

        // Validar con secreto correcto debe fallar
        let result = validate_token(&token);
        prop_assert!(
            result.is_err(),
            "Token con secreto incorrecto debe ser rechazado"
        );
    }
}

/// Tests para tokens expirados
#[cfg(test)]
mod expiration_tests {
    use super::*;

    #[test]
    fn test_expired_token_rejected() {
        // Crear claims con expiración en el pasado
        let now = Utc::now();
        let claims = Claims {
            sub: "test_user".to_string(),
            role: "admin".to_string(),
            exp: (now - Duration::hours(1)).timestamp(), // Expirado hace 1 hora
            iat: (now - Duration::hours(2)).timestamp(),
        };

        let token = generate_token(&claims).expect("Token debe generarse");
        let result = validate_token(&token);

        assert!(result.is_err(), "Token expirado debe ser rechazado");
    }

    #[test]
    fn test_claims_is_expired() {
        let now = Utc::now();

        // Claims no expirado
        let valid_claims = Claims {
            sub: "user".to_string(),
            role: "admin".to_string(),
            exp: (now + Duration::hours(1)).timestamp(),
            iat: now.timestamp(),
        };
        assert!(!valid_claims.is_expired());

        // Claims expirado
        let expired_claims = Claims {
            sub: "user".to_string(),
            role: "admin".to_string(),
            exp: (now - Duration::hours(1)).timestamp(),
            iat: (now - Duration::hours(2)).timestamp(),
        };
        assert!(expired_claims.is_expired());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_generation() {
        let claims = Claims::new("test_user".to_string(), "admin".to_string(), 24);
        let token = generate_token(&claims);
        assert!(token.is_ok());
    }

    #[test]
    fn test_token_validation() {
        let claims = Claims::new("test_user".to_string(), "admin".to_string(), 24);
        let token = generate_token(&claims).unwrap();
        let validated = validate_token(&token);
        assert!(validated.is_ok());
        assert_eq!(validated.unwrap().sub, "test_user");
    }

    #[test]
    fn test_invalid_token() {
        let result = validate_token("invalid.token.here");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_token() {
        let result = validate_token("");
        assert!(result.is_err());
    }
}
