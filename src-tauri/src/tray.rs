use std::time::{Instant, SystemTime};

use tauri::{
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{TrayIcon, TrayIconBuilder},
    AppHandle, Manager, Wry,
};

use crate::{
    lock,
    pomodoro::{format_snooze_action, TimerStatus},
    Runtime,
};

pub struct TrayHandles {
    pub icon: TrayIcon<Wry>,
    pub status: MenuItem<Wry>,
    pub start_pause: MenuItem<Wry>,
    pub reset: MenuItem<Wry>,
    pub snooze: MenuItem<Wry>,
    pub send_away: MenuItem<Wry>,
    pub character_fox: Option<CheckMenuItem<Wry>>,
}

pub fn build_tray(app: &tauri::App) -> tauri::Result<TrayHandles> {
    let status = MenuItem::with_id(app, "status", "Work ready", false, None::<&str>)?;
    let start_pause = MenuItem::with_id(app, "start-pause", "Start work", true, None::<&str>)?;
    let reset = MenuItem::with_id(app, "reset", "Reset", false, None::<&str>)?;
    let separator_stage = PredefinedMenuItem::separator(app)?;
    let test_item = MenuItem::with_id(
        app,
        "test-appearance",
        "Make an appearance",
        true,
        None::<&str>,
    )?;
    let send_away = MenuItem::with_id(
        app,
        "send-away",
        "Send them on their way",
        false,
        None::<&str>,
    )?;
    let snooze = MenuItem::with_id(app, "snooze", "Snooze for 1 hour", true, None::<&str>)?;

    let character_fox = if cfg!(debug_assertions) {
        Some(CheckMenuItem::with_id(
            app,
            "character-fox",
            "Fox",
            true,
            true,
            None::<&str>,
        )?)
    } else {
        None
    };
    let debug_menu = if cfg!(debug_assertions) {
        let test_random = MenuItem::with_id(
            app,
            "test-random",
            "Make a random appearance",
            true,
            None::<&str>,
        )?;
        let character_menu = if let Some(fox) = character_fox.as_ref() {
            Some(Submenu::with_id_and_items(
                app,
                "character",
                "Character",
                true,
                &[fox as &dyn IsMenuItem<Wry>],
            )?)
        } else {
            None
        };
        let mut debug_items: Vec<&dyn IsMenuItem<Wry>> = vec![&test_random];
        if let Some(submenu) = character_menu.as_ref() {
            debug_items.push(submenu);
        }
        Some(Submenu::with_id_and_items(
            app,
            "debug",
            "Debug",
            true,
            &debug_items,
        )?)
    } else {
        None
    };

    let separator_app = PredefinedMenuItem::separator(app)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![
        &status,
        &start_pause,
        &reset,
        &separator_stage,
        &test_item,
        &send_away,
        &snooze,
    ];
    if let Some(menu) = debug_menu.as_ref() {
        items.push(menu);
    }
    items.push(&separator_app);
    items.push(&settings);
    items.push(&quit);

    let menu = Menu::with_items(app, &items)?;

    let tray_icon = {
        #[cfg(target_os = "macos")]
        let builder = TrayIconBuilder::with_id("aside-tray")
            .icon(tauri::include_image!("icons/tray-template.png"))
            .icon_as_template(true);

        #[cfg(target_os = "windows")]
        let builder = {
            let icon = if windows_taskbar_uses_light_theme() {
                tauri::include_image!("icons/tray-light.png")
            } else {
                tauri::include_image!("icons/tray-dark.png")
            };
            TrayIconBuilder::with_id("aside-tray").icon(icon)
        };

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let builder = TrayIconBuilder::with_id("aside-tray")
            .icon(tauri::include_image!("icons/tray-dark.png"));

        builder
    }
    .tooltip("Aside - Work ready")
    .menu(&menu)
    .on_menu_event(|app, event| match event.id().as_ref() {
        "start-pause" => crate::on_start_pause(app),
        "reset" => crate::reset_timer(app),
        "snooze" => crate::on_snooze_toggle(app),
        "test-appearance" => {
            let _ = crate::start_appearance(app, crate::pomodoro::TRIGGER_TRAY_TEST);
        }
        "test-random" => {
            let _ = crate::start_appearance(app, crate::random::TRIGGER_RANDOM);
        }
        "character-fox" => {
            crate::set_debug_character(app, crate::appearance::TEST_CHARACTER_ID)
        }
        "send-away" => crate::send_away(app),
        "settings" => crate::open_settings(app),
        "quit" => app.exit(0),
        _ => {}
    })
    .build(app)?;

    Ok(TrayHandles {
        icon: tray_icon,
        status,
        start_pause,
        reset,
        snooze,
        send_away,
        character_fox,
    })
}

pub fn refresh_tray(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    let snapshot = {
        let pomodoro = lock(&runtime.pomodoro);
        pomodoro.snapshot(Instant::now(), SystemTime::now())
    };
    let snooze_minutes = lock(&runtime.settings).snooze_minutes;
    let presenting = lock(&runtime.appearance).is_presenting();
    let tray_guard = lock(&runtime.tray);
    let Some(tray) = tray_guard.as_ref() else {
        return;
    };

    let start_text = match snapshot.status {
        TimerStatus::Ready => format!("Start {}", snapshot.phase.noun().to_lowercase()),
        TimerStatus::Running => "Pause".into(),
        TimerStatus::Paused => "Resume".into(),
    };
    let snooze_text = if snapshot.snoozed {
        "Resume appearances".into()
    } else {
        format_snooze_action(snooze_minutes)
    };

    let _ = tray.status.set_text(&snapshot.label);
    let _ = tray.start_pause.set_text(&start_text);
    let _ = tray.reset.set_enabled(snapshot.status != TimerStatus::Ready);
    let _ = tray.send_away.set_enabled(presenting);
    let _ = tray.snooze.set_text(&snooze_text);
    let _ = tray
        .icon
        .set_tooltip(Some(&format!("Aside - {}", snapshot.label)));
}

pub fn sync_character_checks(app: &AppHandle, selected_id: &str) {
    let runtime = app.state::<Runtime>();
    let tray_guard = lock(&runtime.tray);
    let Some(tray) = tray_guard.as_ref() else {
        return;
    };
    if let Some(fox) = tray.character_fox.as_ref() {
        let _ = fox.set_checked(selected_id == crate::appearance::TEST_CHARACTER_ID);
    }
}

#[cfg(target_os = "windows")]
fn windows_taskbar_uses_light_theme() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let subkey: Vec<u16> =
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
            .encode_utf16()
            .collect();
    let value: Vec<u16> = "SystemUsesLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    status == 0 && data != 0
}
