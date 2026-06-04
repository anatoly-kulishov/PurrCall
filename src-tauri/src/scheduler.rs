use crate::alert_engine::check_and_fire_alerts;
use crate::state::AppState;
use chrono::Local;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub fn start_scheduler(app: AppHandle, state: Arc<AppState>) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        loop {
            if let Err(e) = rt.block_on(tick(&app, &state)) {
                eprintln!("scheduler tick error: {e}");
            }
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}

async fn tick(app: &AppHandle, state: &Arc<AppState>) -> anyhow::Result<()> {
    let db = state.db.lock();
    let settings = db.get_settings()?;
    drop(db);

    if in_silent_hours(&settings) {
        return Ok(());
    }

    check_and_fire_alerts(app, state).await?;

    if state.last_sync.lock().elapsed() > Duration::from_secs(120) {
        let _ = crate::commands::sync_all_internal(state.clone()).await;
        *state.last_sync.lock() = std::time::Instant::now();
    }

    Ok(())
}

fn in_silent_hours(settings: &crate::models::AppSettings) -> bool {
    let (Some(start), Some(end)) = (
        settings.silent_hours_start.as_deref(),
        settings.silent_hours_end.as_deref(),
    ) else {
        return false;
    };
    let now = Local::now().time();
    let parse = |s: &str| {
        let parts: Vec<u32> = s.split(':').filter_map(|p| p.parse().ok()).collect();
        if parts.len() >= 2 {
            chrono::NaiveTime::from_hms_opt(parts[0], parts[1], 0)
        } else {
            None
        }
    };
    let Some(start_t) = parse(start) else { return false };
    let Some(end_t) = parse(end) else { return false };
    if start_t < end_t {
        now >= start_t && now < end_t
    } else {
        now >= start_t || now < end_t
    }
}

pub fn on_system_resume(app: AppHandle, state: Arc<AppState>) {
    let _ = app.emit("system:resumed", ());
    let rt = tokio::runtime::Runtime::new().expect("tokio");
    let _ = rt.block_on(tick(&app, &state));
}
