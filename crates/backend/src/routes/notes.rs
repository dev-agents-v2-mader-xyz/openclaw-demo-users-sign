use crate::auth::AuthUser;
use crate::errors::ApiError;
use chrono::{DateTime, Utc};
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::State;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct NoteSummary {
    pub id: Uuid,
    pub title: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct NoteDetail {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct NoteInput {
    pub title: String,
    pub body: String,
}

#[rocket::get("/notes")]
pub async fn list_notes(
    auth: AuthUser,
    pool: &State<PgPool>,
) -> Result<Json<Vec<NoteSummary>>, ApiError> {
    let rows = sqlx::query!(
        "SELECT id, title, updated_at FROM notes WHERE user_id = $1 ORDER BY updated_at DESC",
        auth.user_id
    )
    .fetch_all(pool.inner())
    .await?;

    let notes = rows
        .into_iter()
        .map(|r| NoteSummary {
            id: r.id,
            title: r.title,
            updated_at: r.updated_at,
        })
        .collect();

    Ok(Json(notes))
}

#[rocket::post("/notes", data = "<input>")]
pub async fn create_note(
    auth: AuthUser,
    pool: &State<PgPool>,
    input: Json<NoteInput>,
) -> Result<(Status, Json<NoteDetail>), ApiError> {
    let row = sqlx::query!(
        "INSERT INTO notes (user_id, title, body) VALUES ($1, $2, $3) RETURNING id, title, body, created_at, updated_at",
        auth.user_id,
        input.title,
        input.body
    )
    .fetch_one(pool.inner())
    .await?;

    Ok((
        Status::Created,
        Json(NoteDetail {
            id: row.id,
            title: row.title,
            body: row.body,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }),
    ))
}

#[rocket::get("/notes/<id>")]
pub async fn get_note(
    auth: AuthUser,
    pool: &State<PgPool>,
    id: &str,
) -> Result<Json<NoteDetail>, ApiError> {
    let note_id = Uuid::parse_str(id).map_err(|_| ApiError::NotFound)?;

    let row = sqlx::query!(
        "SELECT id, title, body, created_at, updated_at FROM notes WHERE id = $1 AND user_id = $2",
        note_id,
        auth.user_id
    )
    .fetch_optional(pool.inner())
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(Json(NoteDetail {
        id: row.id,
        title: row.title,
        body: row.body,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

#[rocket::put("/notes/<id>", data = "<input>")]
pub async fn update_note(
    auth: AuthUser,
    pool: &State<PgPool>,
    id: &str,
    input: Json<NoteInput>,
) -> Result<Json<NoteDetail>, ApiError> {
    let note_id = Uuid::parse_str(id).map_err(|_| ApiError::NotFound)?;

    let row = sqlx::query!(
        "UPDATE notes SET title = $1, body = $2 WHERE id = $3 AND user_id = $4 RETURNING id, title, body, created_at, updated_at",
        input.title,
        input.body,
        note_id,
        auth.user_id
    )
    .fetch_optional(pool.inner())
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(Json(NoteDetail {
        id: row.id,
        title: row.title,
        body: row.body,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

#[rocket::delete("/notes/<id>")]
pub async fn delete_note(
    auth: AuthUser,
    pool: &State<PgPool>,
    id: &str,
) -> Result<Status, ApiError> {
    let note_id = Uuid::parse_str(id).map_err(|_| ApiError::NotFound)?;

    let result = sqlx::query!(
        "DELETE FROM notes WHERE id = $1 AND user_id = $2",
        note_id,
        auth.user_id
    )
    .execute(pool.inner())
    .await?;

    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }

    Ok(Status::NoContent)
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{encode, EncodingKey, Header};
    use rocket::http::{ContentType, Header as RocketHeader, Status};
    use rocket::local::blocking::Client;
    use serde::Serialize;

    #[derive(Serialize)]
    struct TestClaims {
        sub: String,
        exp: u64,
        iat: u64,
    }

    fn make_token(user_id: &str, secret: &str, exp_offset_secs: i64) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let exp = if exp_offset_secs >= 0 {
            now + exp_offset_secs as u64
        } else {
            now.saturating_sub((-exp_offset_secs) as u64)
        };
        let claims = TestClaims {
            sub: user_id.to_string(),
            exp,
            iat: now,
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap()
    }

    fn test_client() -> Client {
        Client::tracked(crate::build_rocket()).expect("valid rocket instance")
    }

    fn jwt_secret() -> String {
        std::env::var("SUPABASE_JWT_SECRET").unwrap_or_else(|_| "test-secret".to_string())
    }

    #[test]
    fn list_notes_rejects_missing_auth() {
        let client = test_client();
        let resp = client.get("/api/notes").dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn list_notes_rejects_expired_token() {
        let client = test_client();
        let secret = jwt_secret();
        let token = make_token("00000000-0000-0000-0000-000000000001", &secret, -3600);
        let resp = client
            .get("/api/notes")
            .header(RocketHeader::new(
                "Authorization",
                format!("Bearer {token}"),
            ))
            .dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn get_note_returns_404_for_missing_auth() {
        let client = test_client();
        let resp = client
            .get("/api/notes/00000000-0000-0000-0000-000000000099")
            .dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn create_note_returns_401_without_token() {
        let client = test_client();
        let resp = client
            .post("/api/notes")
            .header(ContentType::JSON)
            .body(r#"{"title":"t","body":"b"}"#)
            .dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn update_note_returns_401_without_token() {
        let client = test_client();
        let resp = client
            .put("/api/notes/00000000-0000-0000-0000-000000000099")
            .header(ContentType::JSON)
            .body(r#"{"title":"t","body":"b"}"#)
            .dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn delete_note_returns_401_without_token() {
        let client = test_client();
        let resp = client
            .delete("/api/notes/00000000-0000-0000-0000-000000000099")
            .dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }
}
