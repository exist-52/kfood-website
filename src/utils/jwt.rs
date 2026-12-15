use axum::http::StatusCode;
use chrono::{self, Duration, Utc};
use dotenvy_macro::dotenv;
use jsonwebtoken::{self, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::utils::custom_err::AppErr;

#[derive(Serialize, Deserialize)]
struct Claims {
    exp: usize,
    iat: usize,
}

pub fn create_token() -> Result<String, AppErr> {
    let mut now = Utc::now();
    let iat = now.timestamp() as usize;
    let expires_in = Duration::hours(1);
    now += expires_in;
    let exp = now.timestamp() as usize;
    let claims = Claims { exp, iat };
    let secret = dotenv!("JWT");
    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|err| AppErr::InternalServerError(err.to_string()))?;
    encode(&Header::default(), &claims, &key)
        .map_err(|err| AppErr::InternalServerError(err.to_string()))
}

pub fn is_token_valid(token: &str) -> Result<bool, AppErr> {
    let secret = dotenv!("JWT");
    let key = DecodingKey::from_secret(secret.as_bytes())
        .map_err(|err| AppErr::InternalServerError(err.to_string()))?;
    decode::<Claims>(
        token,
        &key,
        &Validation::new(jsonwebtoken::Algorithm::HS256),
    )
    .map_err(|err| AppErr::InternalServerError(err.to_string()))?;
    Ok(true)
}
