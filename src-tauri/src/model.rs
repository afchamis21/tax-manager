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
    pub logged_in: bool,
    pub user_email: Option<String>,
}
