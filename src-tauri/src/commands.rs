use crate::alert_engine::hide_overlay;
use crate::models::{
    AccountDto, AlertPayload, AppSettings, NextEventDto, OAuthStatus, SyncResult,
};
use crate::oauth::{clear_token, oauth_start, oauth_status, save_token, StoredToken};
use crate::providers::{seed_mock_provider, sync_google_account, sync_microsoft_account};
use crate::state::AppState;
use chrono::Utc;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};

#[tauri::command]
pub fn get_next_event(state: State<'_, Arc<AppState>>) -> Result<Option<NextEventDto>, String> {
    let db = state.db.lock();
    let next = db.next_upcoming_event().map_err(|e| e.to_string())?;
    Ok(next.map(|(id, ev)| {
        let minutes_left = (ev.start_at - Utc::now()).num_minutes().max(0);
        NextEventDto {
            title: ev.title,
            start: ev.start_at.to_rfc3339(),
            conference_url: ev.conference_url,
            minutes_left,
            event_id: id,
        }
    }))
}

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> Result<AppSettings, String> {
    state
        .db
        .lock()
        .get_settings()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(
    settings: AppSettings,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    state
        .db
        .lock()
        .save_settings(&settings)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_accounts(state: State<'_, Arc<AppState>>) -> Result<Vec<AccountDto>, String> {
    state
        .db
        .lock()
        .list_accounts()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn disconnect_account(id: String, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let db = state.db.lock();
    let accounts = db.list_accounts().map_err(|e| e.to_string())?;
    if let Some(acc) = accounts.iter().find(|a| a.id == id) {
        let _ = clear_token(&acc.provider);
    }
    db.disconnect_account(&id).map_err(|e| e.to_string())
}

pub async fn trigger_test_alert_impl(
    app: AppHandle,
    state: Arc<AppState>,
    stage: String,
) -> Result<(), String> {
    let settings = state
        .db
        .lock()
        .get_settings()
        .map_err(|e| e.to_string())?;
    let payload = AlertPayload {
        stage: stage.clone(),
        title: "Demo: Team standup".into(),
        start: (Utc::now() + chrono::Duration::minutes(5)).to_rfc3339(),
        minutes_left: match stage.as_str() {
            "t0" => 0,
            "t1" => 1,
            _ => 5,
        },
        conference_url: Some("https://meet.google.com/demo-purrcall".into()),
        event_id: "demo".into(),
        professional_mode: settings.professional_mode,
    };
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = crate::alert_engine::position_overlay_near_cursor(&w);
        w.show().map_err(|e| e.to_string())?;
        let _ = w.emit("alert:show", &payload);
    }
    let _ = app.emit("alert:stage", &payload);
    let _ = app.emit("alert:play-sound", &stage);
    Ok(())
}

#[tauri::command]
pub async fn trigger_test_alert(
    stage: String,
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    trigger_test_alert_impl(app, state.inner().clone(), stage).await
}

#[tauri::command]
pub fn snooze_alert(minutes: i64, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    *state.snoozed_until.lock() =
        Some(Utc::now() + chrono::Duration::minutes(minutes));
    Ok(())
}

#[tauri::command]
pub fn dismiss_alert(app: AppHandle) -> Result<(), String> {
    hide_overlay(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_meeting_url(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn oauth_start_cmd(provider: String) -> Result<String, String> {
    oauth_start(&provider).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn oauth_status_cmd() -> Result<Vec<OAuthStatus>, String> {
    Ok(oauth_status())
}

#[tauri::command]
pub async fn sync_now(state: State<'_, Arc<AppState>>) -> Result<SyncResult, String> {
    sync_all_internal(state.inner().clone())
        .await
        .map_err(|e| e.to_string())
}

pub async fn sync_all_internal(state: Arc<AppState>) -> anyhow::Result<SyncResult> {
    let mut total = 0usize;
    let accounts = {
        let guard = state.db.lock();
        guard.list_accounts()?
    };

    if accounts.is_empty() {
        let guard = state.db.lock();
        total = seed_mock_provider(&guard)?;
        return Ok(SyncResult {
            events_synced: total,
            message: "Seeded demo events (connect Google/Microsoft or use demo)".into(),
        });
    }

    let db_arc = state.db.clone();
    for acc in accounts {
        let n = match acc.provider.as_str() {
            "google" => sync_google_account(db_arc.clone(), &acc.id).await?,
            "microsoft" => sync_microsoft_account(db_arc.clone(), &acc.id).await?,
            "mock" => 0,
            _ => 0,
        };
        total += n;
    }

    Ok(SyncResult {
        events_synced: total,
        message: format!("Synced {total} events"),
    })
}

#[tauri::command]
pub fn seed_demo_events(state: State<'_, Arc<AppState>>) -> Result<usize, String> {
    state
        .db
        .lock()
        .seed_demo_events()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn connect_demo(
    state: State<'_, Arc<AppState>>,
) -> Result<SyncResult, String> {
    let db = state.db.lock();
    db.upsert_account("mock", Some("demo@purrcall.local"), Some("Demo"))
        .map_err(|e| e.to_string())?;
    let n = seed_mock_provider(&db).map_err(|e| e.to_string())?;
    drop(db);
    Ok(SyncResult {
        events_synced: n,
        message: "Demo calendar connected".into(),
    })
}

#[tauri::command]
pub async fn complete_oauth_mock(
    provider: String,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    save_token(
        &provider,
        &StoredToken {
            access_token: "mock-token".into(),
            refresh_token: None,
            expires_at: None,
        },
    )
    .map_err(|e| e.to_string())?;
    let db = state.db.lock();
    db.upsert_account(
        &provider,
        Some(&format!("user@{provider}.test")),
        Some(&format!("{provider} user")),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn eventkit_available_cmd() -> bool {
    crate::providers::eventkit::eventkit_available()
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.show().map_err(|e| e.to_string())?;
        w.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}
