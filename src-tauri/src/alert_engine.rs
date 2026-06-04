use crate::models::AlertPayload;
use crate::state::AppState;
use chrono::Utc;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

pub async fn check_and_fire_alerts(app: &AppHandle, state: &Arc<AppState>) -> anyhow::Result<()> {
    if let Some(until) = *state.snoozed_until.lock() {
        if Utc::now() < until {
            return Ok(());
        }
        *state.snoozed_until.lock() = None;
    }

    let db = state.db.lock();
    let settings = db.get_settings()?;
    let events = db.events_in_range(Utc::now(), Utc::now() + chrono::Duration::hours(2))?;
    drop(db);

    let now = Utc::now();
    for (event_id, event) in events {
        if settings.skip_all_day && event.is_all_day {
            continue;
        }
        let minutes_left = (event.start_at - now).num_minutes();
        for offset in &settings.offsets_minutes {
            if minutes_left == *offset {
                let stage = stage_name(*offset);
                let db = state.db.lock();
                if db.was_fired(&event_id, stage)? {
                    continue;
                }
                db.mark_fired(&event_id, stage)?;
                drop(db);

                let payload = AlertPayload {
                    stage: stage.into(),
                    title: event.title.clone(),
                    start: event.start_at.to_rfc3339(),
                    minutes_left,
                    conference_url: event.conference_url.clone(),
                    event_id: event_id.clone(),
                    professional_mode: settings.professional_mode,
                };

                show_overlay_window(app, &payload)?;
                let _ = app.emit("alert:stage", &payload);
                if settings.sound_enabled {
                    let _ = app.emit("alert:play-sound", &payload.stage);
                }
            }
        }
    }
    Ok(())
}

fn stage_name(offset: i64) -> &'static str {
    match offset {
        5 => "t5",
        1 => "t1",
        0 => "t0",
        _ => "custom",
    }
}

fn show_overlay_window(app: &AppHandle, payload: &AlertPayload) -> anyhow::Result<()> {
    if let Some(window) = app.get_webview_window("overlay") {
        position_overlay_near_cursor(&window)?;
        window.show()?;
        let _ = window.emit("alert:show", payload);
    }
    Ok(())
}

pub fn position_overlay_near_cursor(
    window: &tauri::WebviewWindow,
) -> anyhow::Result<()> {
    use tauri::{LogicalPosition, PhysicalPosition, Position};

    let size = window.inner_size()?;
    let margin = 24.0;
    let scale = window.scale_factor()?;

    if let Ok(cursor) = window.cursor_position() {
        let x = (cursor.x - size.width as f64 - margin).max(margin);
        let y = (cursor.y - size.height as f64 - margin).max(margin);
        window.set_position(Position::Physical(PhysicalPosition::new(
            x as i32,
            y as i32,
        )))?;
        return Ok(());
    }

    if let Ok(monitor) = window.current_monitor() {
        if let Some(m) = monitor {
            let pos = m.position();
            let mon_size = m.size();
            let x = (pos.x as f64 + mon_size.width as f64 - size.width as f64 - margin) / scale;
            let y = (pos.y as f64 + mon_size.height as f64 - size.height as f64 - margin) / scale;
            window.set_position(Position::Logical(LogicalPosition::new(x, y)))?;
        }
    }
    Ok(())
}

pub fn hide_overlay(app: &AppHandle) -> anyhow::Result<()> {
    if let Some(window) = app.get_webview_window("overlay") {
        window.hide()?;
    }
    Ok(())
}
