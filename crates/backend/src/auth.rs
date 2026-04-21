use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use rocket::http::Status;
use rocket::request::{FromRequest, Outcome, Request};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    #[allow(dead_code)]
    exp: u64,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("missing authorization header")]
    MissingHeader,
    #[error("invalid authorization header format")]
    InvalidHeader,
    #[error("invalid token")]
    InvalidToken,
    #[error("invalid user id in token")]
    InvalidUserId,
}

pub struct JwtSecret(pub String);
pub struct SupabaseIssuer(pub String);

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthUser {
    type Error = AuthError;

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let auth_header = match req.headers().get_one("Authorization") {
            Some(h) => h,
            None => return Outcome::Error((Status::Unauthorized, AuthError::MissingHeader)),
        };

        let token = match auth_header.strip_prefix("Bearer ") {
            Some(t) => t,
            None => return Outcome::Error((Status::Unauthorized, AuthError::InvalidHeader)),
        };

        let secret = match req.rocket().state::<JwtSecret>() {
            Some(s) => &s.0,
            None => return Outcome::Error((Status::Unauthorized, AuthError::InvalidToken)),
        };

        let issuer = req.rocket().state::<SupabaseIssuer>().map(|i| i.0.as_str());

        let key = DecodingKey::from_secret(secret.as_bytes());
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        if let Some(iss) = issuer {
            validation.set_issuer(&[iss]);
        }

        let token_data = match decode::<Claims>(token, &key, &validation) {
            Ok(d) => d,
            Err(_) => return Outcome::Error((Status::Unauthorized, AuthError::InvalidToken)),
        };

        let user_id = match Uuid::parse_str(&token_data.claims.sub) {
            Ok(id) => id,
            Err(_) => return Outcome::Error((Status::Unauthorized, AuthError::InvalidUserId)),
        };

        Outcome::Success(AuthUser { user_id })
    }
}
