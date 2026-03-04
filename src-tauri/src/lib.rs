mod model;

use std::sync::Mutex;

use chrono::{Duration, Utc};
use tauri::{self, AppHandle, Emitter, Manager, State};

use crate::model::{Session, ToastLevel, ToastPayload, User};

#[derive(Default)]
struct AuthState {
    session: Option<model::Session>
}

fn toast(payload: ToastPayload, app: &AppHandle) {
    let _ = app.emit("toast", payload);
}

#[tauri::command]
fn login(email: String, password: String, auth_state: State<'_, Mutex<AuthState>>, app: AppHandle) -> Result<bool, String> {
    if email == "admin@test.com" && password == "abc123" {
        let mut auth_state = auth_state.lock().map_err(|_| "Faileed to lock AuthState")?;
        auth_state.session = Some(Session {
            user: User::default_admin(),
            expires_at: Utc::now() + Duration::hours(24)
        });

        toast(ToastPayload { message: String::from("Logged in!"), level: ToastLevel::Success }, &app);

        Ok(true)
    } else {
        toast(ToastPayload { message: String::from("Invalid credentials!"), level: ToastLevel::Error }, &app);

        Ok(false)
    }
}

#[tauri::command]
fn logout(auth_state: State<'_, Mutex<AuthState>>) -> Result<(), String> {
    let mut auth_state = auth_state.lock().map_err(|_| "Faileed to lock AuthState")?;
    auth_state.session = None;
    Ok(())
}

#[tauri::command]
fn get_session(auth_state: State<'_, Mutex<AuthState>>) -> Result<Option<Session>, String> {
    let auth_state = auth_state.lock().map_err(|_| "Failed to lock AuthState")?;
    
    Ok(auth_state.session.clone())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(Mutex::new(AuthState::default()));
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![login, logout, get_session])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
