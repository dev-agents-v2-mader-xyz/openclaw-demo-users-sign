use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotePayload {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupabaseTokenResponse {
    pub access_token: String,
    pub token_type: String,
}

/// Format an ISO8601 timestamp into a human-friendly string.
pub fn format_updated_at(iso: &str) -> String {
    // Simple approach: just show the date portion for now.
    // In a real app we'd parse and compute relative time.
    if iso.len() >= 10 {
        iso[..10].to_string()
    } else {
        iso.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_updated_at_full_iso() {
        assert_eq!(format_updated_at("2024-01-15T10:30:00Z"), "2024-01-15");
    }

    #[test]
    fn format_updated_at_short() {
        assert_eq!(format_updated_at("2024-01"), "2024-01");
    }

    #[test]
    fn format_updated_at_empty() {
        assert_eq!(format_updated_at(""), "");
    }
}
