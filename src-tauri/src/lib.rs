mod alert_engine;
mod commands;
mod db;
mod links;
mod models;
mod oauth;
mod providers;
mod scheduler;
mod state;

use state::AppState;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_autostart::MacosLauncher;

pub fn run_seed_cli() -> anyhow::Result<usize> {
    let state = AppState::new()?;
    let n = state.db.lock().seed_demo_events()?;
    Ok(n)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState::new().expect("failed to open database");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(state.clone())
        .setup(move |app| {
            setup_windows(app)?;
            setup_tray(app)?;
            scheduler::start_scheduler(app.handle().clone(), state.clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_next_event,
            commands::get_settings,
            commands::save_settings,
            commands::list_accounts,
            commands::disconnect_account,
            commands::trigger_test_alert,
            commands::snooze_alert,
            commands::dismiss_alert,
            commands::open_meeting_url,
            commands::oauth_start_cmd,
            commands::oauth_status_cmd,
            commands::sync_now,
            commands::seed_demo_events,
            commands::connect_demo,
            commands::complete_oauth_mock,
            commands::show_main_window,
            commands::eventkit_available_cmd,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::Resumed = event {
                let state = app.state::<Arc<AppState>>().inner().clone();
                scheduler::on_system_resume(app.clone(), state);
            }
        });
}

fn setup_windows(app: &tauri::App) -> tauri::Result<()> {
    if app.get_webview_window("overlay").is_none() {
        WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("/overlay".into()))
            .title("PurrCall Alert")
            .inner_size(420.0, 520.0)
            .decorations(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .visible(false)
            .skip_taskbar(true)
            .resizable(false)
            .build()?;
    }
    Ok(())
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let open_i = MenuItem::with_id(app, "open", "Open PurrCall", true, None::<&str>)?;
    let test_i = MenuItem::with_id(app, "test_t5", "Test T-5 alert", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_i, &test_i, &quit_i])?;

    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .tooltip("PurrCall")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                let _ = commands::show_main_window(app.clone());
            }
            "test_t5" => {
                let state = app.state::<Arc<AppState>>().inner().clone();
                let _ = tauri::async_runtime::block_on(commands::trigger_test_alert_impl(
                    app.clone(),
                    state,
                    "t5".into(),
                ));
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let _ = commands::show_main_window(app.clone());
            }
        })
        .build(app)?;

    Ok(())
}
