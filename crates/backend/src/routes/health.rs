use rocket::serde::json::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[rocket::get("/health")]
pub fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[rocket::get("/health")]
pub fn health_root() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[cfg(test)]
mod tests {
    use rocket::http::Status;
    use rocket::local::blocking::Client;

    fn test_client() -> Client {
        Client::tracked(crate::build_rocket()).expect("valid rocket instance")
    }

    #[test]
    fn health_returns_200() {
        let client = test_client();
        let resp = client.get("/api/health").dispatch();
        assert_eq!(resp.status(), Status::Ok);
        let body = resp.into_string().unwrap();
        assert!(body.contains("ok"));
    }
}
