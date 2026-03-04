use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastLevel {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Clone, Serialize)]
pub struct ToastPayload {
    pub message: String,
    pub level: ToastLevel,
}

#[derive(Clone, Serialize, Default)]
pub struct Session {
    pub user: User,
    pub expires_at: DateTime<Utc>
}

#[derive(Clone, Serialize, Default)]
pub struct User {
    pub email: String,
    pub accent_color: String
}

impl User {
    pub fn default_admin() -> Self {
        Self {
            email: "admin@test.com".to_string(),
            accent_color: "cyan-500".to_string(),
        }
    }
}