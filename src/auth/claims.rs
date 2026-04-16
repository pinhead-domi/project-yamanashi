use crate::AppError;
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid, // The Keycloak User ID
    pub preferred_username: Option<String>,
}

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    n: String,
    e: String,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[async_trait]
impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        println!("I was called!");

        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .filter(|h| h.starts_with("Bearer "))
            .map(|h| &h[7..])
            .ok_or_else(|| AppError::Internal("Missing Bearer token".into()))?;

        let header = decode_header(auth_header).map_err(|e| AppError::Internal(e.to_string()))?;
        let kid = header
            .kid
            .ok_or_else(|| AppError::Internal("No kid in header".into()))?;

        let jwks_url = "http://localhost:8080/realms/wine-realm/protocol/openid-connect/certs";
        let jwks: Jwks = reqwest::get(jwks_url)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .json()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let jwk = jwks
            .keys
            .iter()
            .find(|k| k.kid == kid)
            .ok_or_else(|| AppError::Internal("Key not found".into()))?;

        let decoding_key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&["account"]);

        let token_data = decode::<Claims>(auth_header, &decoding_key, &validation)
            .map_err(|e| AppError::Internal(format!("Validation failed: {}", e)))?;

        println!("Everything seems to be in order!");
        Ok(token_data.claims)
    }
}
