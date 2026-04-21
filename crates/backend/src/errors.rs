use rocket::http::Status;
use rocket::response::{self, Responder, Response};
use rocket::Request;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("not found")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl<'r> Responder<'r, 'static> for ApiError {
    fn respond_to(self, req: &'r Request<'_>) -> response::Result<'static> {
        let status = match &self {
            ApiError::NotFound => Status::NotFound,
            ApiError::Database(e) => {
                tracing::error!("database error: {e}");
                Status::InternalServerError
            }
        };

        let body = match &self {
            ApiError::NotFound => r#"{"error":"not found"}"#,
            ApiError::Database(_) => r#"{"error":"internal server error"}"#,
        };

        Response::build_from(body.respond_to(req)?)
            .status(status)
            .header(rocket::http::ContentType::JSON)
            .ok()
    }
}
