use axum::http::StatusCode;
use chrono::{self, Duration, Utc};
use dotenvy_macro::dotenv;
use jsonwebtoken::{self, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Claims {
    exp: usize,
    iat: usize,
}

pub fn create_token() -> Result<String, StatusCode> {
    let mut now = Utc::now();
    let iat = now.timestamp() as usize;
    let expires_in = Duration::hours(1);
    now += expires_in;
    let exp = now.timestamp() as usize;
    let claims = Claims { exp, iat };
    let secret = dotenv!("JWT");
    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    encode(&Header::default(), &claims, &key).map_err(|_err| StatusCode::INTERNAL_SERVER_ERROR)
}

pub fn is_token_valid(token: &str) -> Result<bool, StatusCode> {
    let secret = dotenv!("JWT");
    let key = DecodingKey::from_secret(secret.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    decode::<Claims>(
        token,
        &key,
        &Validation::new(jsonwebtoken::Algorithm::HS256),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(true)
}
