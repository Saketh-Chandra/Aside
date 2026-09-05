mod appearance;

use std::{sync::Mutex, thread, time::Duration};

use appearance::{
    AppearanceSession, TerminalEffect, TerminalOutcome, CANCEL_WATCHDOG_MS,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, RunEvent, State, WindowEvent,
};

fn lock_session(state: &Mutex<AppearanceSession>) -> std::sync::MutexGuard<'_, AppearanceSession> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn overlay_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("main")
}

fn present_overlay(app: &AppHandle) {
    if let Some(window) = overlay_window(app) {
        if let Err(error) = window.set_ignore_cursor_events(true) {
            eprintln!("failed to enable click-through: {error}");
        }
        if let Err(error) = window.show() {
            eprintln!("failed to show overlay: {error}");
        }
    }
}

fn hide_overlay(app: &AppHandle) {
    if let Some(window) = overlay_window(app) {
        if let Err(error) = window.hide() {
            eprintln!("failed to hide overlay: {error}");
        }
    }
}

fn start_test_appearance(app: &AppHandle) {
    let Some(state) = app.try_state::<Mutex<AppearanceSession>>() else {
        return;
    };
    let start = lock_session(&state).try_start();
    let Some(start) = start else {
        return;
    };

    present_overlay(app);
    if let Err(error) = app.emit_to("main", "appearance://start", start) {
        eprintln!("failed to emit appearance start: {error}");
    }
}

fn send_away(app: &AppHandle) {
    let Some(state) = app.try_state::<Mutex<AppearanceSession>>() else {
        return;
    };
    let cancel = lock_session(&state).try_send_away();
    let Some(cancel) = cancel else {
        return;
    };

    if let Err(error) = app.emit_to("main", "appearance://cancel", cancel.clone()) {
        eprintln!("failed to emit appearance cancel: {error}");
    }

    start_cancel_watchdog(app.clone(), cancel.appearance_id);
}

fn start_cancel_watchdog(app: AppHandle, appearance_id: String) {
    tauri::async_runtime::spawn_blocking(move || {
        thread::sleep(Duration::from_millis(CANCEL_WATCHDOG_MS));

        let Some(state) = app.try_state::<Mutex<AppearanceSession>>() else {
            return;
        };
        let should_hide = lock_session(&state).force_idle_if_cancelling(&appearance_id);
        drop(state);

        if should_hide {
            eprintln!("appearance {appearance_id} cancel watchdog force-hid the overlay");
            hide_overlay(&app);
        }
    });
}

fn apply_terminal_report(
    app: &AppHandle,
    appearance_id: String,
    outcome: TerminalOutcome,
) -> Result<(), String> {
    let state = app.state::<Mutex<AppearanceSession>>();
    let effect = lock_session(&state).report(&appearance_id, outcome);
    if effect == TerminalEffect::ReturnedToIdle {
        hide_overlay(app);
    }
    Ok(())
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let test_item = MenuItem::with_id(app, "test-appearance", "Make an appearance", true, None::<&str>)?;
    let send_away_item = MenuItem::with_id(app, "send-away", "Send them on their way", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&test_item, &send_away_item, &quit_item])?;

    let icon = app
        .default_window_icon()
        .expect("bundled window icon")
        .clone();

    TrayIconBuilder::with_id("aside-tray")
        .icon(icon)
        .tooltip("Aside")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "test-appearance" => start_test_appearance(app),
            "send-away" => send_away(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    Ok(())
}

#[tauri::command]
fn overlay_ready(state: State<Mutex<AppearanceSession>>) {
    lock_session(&state).mark_overlay_ready();
}

#[tauri::command]
fn appearance_completed(
    appearance_id: String,
    app: AppHandle,
) -> Result<(), String> {
    apply_terminal_report(&app, appearance_id, TerminalOutcome::Completed)
}

#[tauri::command]
fn appearance_cancelled(
    appearance_id: String,
    app: AppHandle,
) -> Result<(), String> {
    apply_terminal_report(&app, appearance_id, TerminalOutcome::Cancelled)
}

#[tauri::command]
fn appearance_failed(
    appearance_id: String,
    message: String,
    app: AppHandle,
) -> Result<(), String> {
    eprintln!("appearance {appearance_id} failed: {message}");
    apply_terminal_report(&app, appearance_id, TerminalOutcome::Failed)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(AppearanceSession::new()))
        .setup(|app| {
            build_tray(app)?;
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_ignore_cursor_events(true);
                let _ = window.hide();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            overlay_ready,
            appearance_completed,
            appearance_cancelled,
            appearance_failed
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::WindowEvent { label, event, .. } = event {
            if label == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    send_away(app_handle);
                    hide_overlay(app_handle);
                }
            }
        }
    });
}
