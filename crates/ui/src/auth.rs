/// Key used to store the Supabase JWT in localStorage.
pub const TOKEN_KEY: &str = "sb_token";

/// Supabase anon key for public API calls (sign-in).
pub fn anon_key() -> &'static str {
    option_env!("SUPABASE_ANON_KEY").unwrap_or(
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZSIsInJlZiI6Inhvcnl5a25yb3d3c29kcmRqdHVhIiwicm9sZSI6ImFub24iLCJpYXQiOjE3NzY3MTQ4MzYsImV4cCI6MjA5MjI5MDgzNn0.LUT1MScw-Z0F6kfp5WLuR-5HsAKWBmEzcz9Jb8C6zfU",
    )
}

/// Supabase project URL — resolved at compile time via env var or fallback.
/// In web builds, this is overridden via the `SUPABASE_URL` env var injected by Trunk.
pub fn supabase_url() -> &'static str {
    option_env!("SUPABASE_URL").unwrap_or("https://xoryyknrowwsodrdjtua.supabase.co")
}

/// Base URL for the Rocket backend API.
pub fn api_base() -> &'static str {
    option_env!("API_BASE_URL").unwrap_or("")
}

#[cfg(feature = "web")]
pub mod storage {
    use super::TOKEN_KEY;
    use gloo_storage::{LocalStorage, Storage};

    pub fn get_token() -> Option<String> {
        LocalStorage::get::<String>(TOKEN_KEY).ok()
    }

    pub fn set_token(token: &str) {
        let _ = LocalStorage::set(TOKEN_KEY, token);
    }

    pub fn clear_token() {
        LocalStorage::delete(TOKEN_KEY);
    }
}

#[cfg(not(feature = "web"))]
pub mod storage {
    pub fn get_token() -> Option<String> {
        None
    }
    pub fn set_token(_token: &str) {}
    pub fn clear_token() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supabase_url_not_empty() {
        assert!(!supabase_url().is_empty());
    }
}
