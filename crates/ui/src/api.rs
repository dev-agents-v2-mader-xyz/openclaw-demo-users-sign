#[cfg(feature = "web")]
pub mod client {
    use crate::auth::{api_base, storage, supabase_url};
    use crate::types::{Note, NotePayload, NoteSummary, SupabaseTokenResponse};
    use gloo_net::http::{Request, RequestBuilder};

    pub async fn sign_in(email: &str, password: &str) -> Result<String, String> {
        let url = format!(
            "{}/auth/v1/token?grant_type=password",
            supabase_url()
        );
        let body = serde_json::json!({ "email": email, "password": password });
        let resp = Request::post(&url)
            .header("apikey", crate::auth::anon_key())
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if resp.status() == 200 {
            let data: SupabaseTokenResponse =
                resp.json().await.map_err(|e| e.to_string())?;
            Ok(data.access_token)
        } else {
            Err("Invalid credentials".to_string())
        }
    }

    fn auth_builder(method: &str, path: &str) -> Result<RequestBuilder, String> {
        let token = storage::get_token().ok_or("Not authenticated")?;
        let url = format!("{}{}", api_base(), path);
        let builder = match method {
            "GET" => Request::get(&url),
            "POST" => Request::post(&url),
            "PUT" => Request::put(&url),
            "DELETE" => Request::delete(&url),
            _ => return Err("Unknown method".to_string()),
        };
        Ok(builder
            .header("Authorization", &format!("Bearer {}", token))
            .header("Content-Type", "application/json"))
    }

    pub async fn list_notes() -> Result<Vec<NoteSummary>, String> {
        let resp = auth_builder("GET", "/api/notes")?
            .build()
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == 200 {
            resp.json().await.map_err(|e| e.to_string())
        } else {
            Err(format!("Error {}", resp.status()))
        }
    }

    pub async fn get_note(id: &str) -> Result<Note, String> {
        let resp = auth_builder("GET", &format!("/api/notes/{}", id))?
            .build()
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == 200 {
            resp.json().await.map_err(|e| e.to_string())
        } else {
            Err(format!("Error {}", resp.status()))
        }
    }

    pub async fn create_note(payload: &NotePayload) -> Result<Note, String> {
        let body = serde_json::to_string(payload).map_err(|e| e.to_string())?;
        let resp = auth_builder("POST", "/api/notes")?
            .body(body)
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == 201 {
            resp.json().await.map_err(|e| e.to_string())
        } else {
            Err(format!("Error {}", resp.status()))
        }
    }

    pub async fn update_note(id: &str, payload: &NotePayload) -> Result<Note, String> {
        let body = serde_json::to_string(payload).map_err(|e| e.to_string())?;
        let resp = auth_builder("PUT", &format!("/api/notes/{}", id))?
            .body(body)
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == 200 {
            resp.json().await.map_err(|e| e.to_string())
        } else {
            Err(format!("Error {}", resp.status()))
        }
    }

    pub async fn delete_note(id: &str) -> Result<(), String> {
        let resp = auth_builder("DELETE", &format!("/api/notes/{}", id))?
            .build()
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == 204 {
            Ok(())
        } else {
            Err(format!("Error {}", resp.status()))
        }
    }
}
