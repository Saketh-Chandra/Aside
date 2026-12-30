mod activity;
mod appearance;
mod autostart;
mod catalog;
mod character;
mod cli;
mod cli_help;
mod cli_text;
pub mod control;
mod diag;
mod ipc;
mod overlay;
mod persist;
mod personal;
mod pomodoro;
mod random;
mod reminder;
mod settings;
mod tray;
mod visits;

use std::{
    path::PathBuf,
    sync::{mpsc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant, SystemTime},
};

use appearance::{
    first_frame_message, frame_deadline_passed, missed_appearance_message, AppearanceSession,
    BudgetCheck, LeadAction, Stage, TerminalEffect, TerminalOutcome, CANCEL_WATCHDOG_MS,
    FIRST_FRAME_BUDGET, SURFACE_LEAD, TEST_CHARACTER_ID,
};
use chrono::{DateTime, FixedOffset, Utc};
use persist::{
    character_state_path, random_state_path, reminder_state_path, settings_path, timer_state_path,
    write_json,
};
use pomodoro::{CompletionKind, Pomodoro, TickOutcome, TimerSnapshot, TimerState, TimerStatus};
use rand::Rng;
use random::{local_offset, Constraints, RandomSchedule, RandomState, RandomTick, TRIGGER_RANDOM};
use reminder::{
    is_away, reminder_needs_persist, ReminderSchedule, ReminderSettings, ReminderState,
    ReminderTick, TickInput,
};
use visits::VisitOutcome;
use serde::Serialize;
use settings::{Settings, SettingsInput};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tray::{refresh_tray, TrayHandles};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    #[serde(flatten)]
    timer: TimerSnapshot,
    random_enabled: bool,
    random_presented_today: u32,
    random_daily_cap: u32,
}

pub(crate) enum VisitReport {
    Appeared,
    Missed,
}

pub(crate) struct Runtime {
    appearance: Mutex<AppearanceSession>,
    pomodoro: Mutex<Pomodoro>,
    random: Mutex<RandomSchedule>,
    reminder: Mutex<ReminderSchedule>,
    reminder_saved: Mutex<ReminderState>,
    personal: Mutex<personal::PersonalRemindersFile>,
    settings: Mutex<Settings>,
    data_dir: PathBuf,
    tray: Mutex<Option<TrayHandles>>,
    settings_ready: Mutex<bool>,
    settings_open_requested: Mutex<bool>,
    onboarding_ready: Mutex<bool>,
    onboarding_open_requested: Mutex<bool>,
    character_id: Mutex<String>,
    character_state: Mutex<character::CharacterState>,
    pending_package_op: Mutex<Option<character::PendingPackageOp>>,
    package_lock: Mutex<()>,
    visit_report: Mutex<Option<mpsc::SyncSender<VisitReport>>>,
    personal_visit_label: Mutex<Option<String>>,
    session_display_override: Mutex<Option<String>>,
    active_display: Mutex<Option<(Stage, overlay::DisplayInfo)>>,
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn overlay_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("main")
}

fn create_overlay_window(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Aside")
        .inner_size(
            overlay::OVERLAY_LOGICAL_WIDTH,
            overlay::OVERLAY_LOGICAL_HEIGHT,
        )
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .resizable(false)
        .maximizable(false)
        .shadow(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
}

fn ensure_overlay(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    if let Some(window) = overlay_window(app) {
        return Some(window);
    }
    match create_overlay_window(app) {
        Ok(window) => Some(window),
        Err(error) => {
            eprintln!("failed to create the appearance surface: {error}");
            None
        }
    }
}

fn resolve_target_display(
    app: &AppHandle,
    override_selector: Option<&str>,
) -> Result<overlay::ResolvedDisplay, String> {
    let displays = overlay::list_displays(app).map_err(|error| error.to_string())?;
    if let Some(selector) = override_selector {
        let found = overlay::resolve_cli_display(&displays, selector)?;
        return Ok(overlay::ResolvedDisplay {
            display: found.clone(),
            fell_back_from_missing_pin: false,
            used_override: true,
        });
    }
    let runtime = app.state::<Runtime>();
    let settings = lock(&runtime.settings).clone();
    let session_override = lock(&runtime.session_display_override).clone();
    drop(runtime);
    let cursor = if settings.display_mode == overlay::DisplayMode::Cursor {
        overlay::cursor_physical_position(app)
    } else {
        None
    };
    overlay::select_target_display(
        &displays,
        settings.display_mode,
        settings.display_key.as_deref(),
        cursor,
        session_override.as_deref(),
    )
    .ok_or_else(|| "No connected Display is available.".to_string())
}

fn ensure_active_display(app: &AppHandle, stage: Stage) -> Option<overlay::DisplayInfo> {
    let runtime = app.state::<Runtime>();
    let locked = lock(&runtime.active_display).clone();
    drop(runtime);
    if let Some((_, display)) = locked {
        match overlay::refresh_locked_display(app, &display.key) {
            Ok(Some(refreshed)) => {
                if refreshed != display {
                    let runtime = app.state::<Runtime>();
                    *lock(&runtime.active_display) = Some((stage, refreshed.clone()));
                }
                return Some(refreshed);
            }
            Ok(None) => return None,
            Err(error) => {
                eprintln!("failed to refresh locked display: {error}");
                return Some(display);
            }
        }
    }
    match resolve_target_display(app, None) {
        Ok(resolved) => {
            if resolved.fell_back_from_missing_pin {
                let runtime = app.state::<Runtime>();
                diag::append(
                    &runtime.data_dir,
                    "Pinned Display is disconnected; falling back temporarily to the primary Display.",
                );
            }
            let runtime = app.state::<Runtime>();
            *lock(&runtime.active_display) = Some((stage, resolved.display.clone()));
            Some(resolved.display)
        }
        Err(error) => {
            eprintln!("failed to resolve target display: {error}");
            None
        }
    }
}

fn reconcile_overlay_placement(app: &AppHandle) {
    let Some(window) = overlay_window(app) else {
        return;
    };
    let Some(runtime) = app.try_state::<Runtime>() else {
        return;
    };
    let locked = lock(&runtime.active_display).clone();
    drop(runtime);
    let Some((stage, display)) = locked else {
        return;
    };
    let target = match overlay::refresh_locked_display(app, &display.key) {
        Ok(Some(refreshed)) => {
            if refreshed != display {
                let runtime = app.state::<Runtime>();
                *lock(&runtime.active_display) = Some((stage, refreshed.clone()));
            }
            refreshed
        }
        _ => display,
    };
    if let Err(error) = overlay::place_on_display(&window, stage, &target) {
        eprintln!("failed to re-place overlay on display: {error}");
    }
}

fn reconcile_active_display(app: &AppHandle) {
    let Some(runtime) = app.try_state::<Runtime>() else {
        return;
    };
    let locked = lock(&runtime.active_display).clone();
    drop(runtime);
    let Some((stage, locked_display)) = locked else {
        return;
    };
    let Ok(Some(refreshed)) = overlay::refresh_locked_display(app, &locked_display.key) else {
        return;
    };
    if refreshed.key != locked_display.key {
        let runtime = app.state::<Runtime>();
        *lock(&runtime.active_display) = Some((stage, refreshed.clone()));
        diag::append(
            &runtime.data_dir,
            "Active Display disconnected mid-Appearance; re-placed onto the primary Display.",
        );
        drop(runtime);
        if let Some(window) = overlay_window(app) {
            if let Err(error) = overlay::place_on_display(&window, stage, &refreshed) {
                eprintln!("failed to re-place overlay after disconnect: {error}");
            }
        }
    }
}

fn show_overlay(app: &AppHandle, stage: Stage) {
    let Some(window) = overlay_window(app) else {
        return;
    };
    if let Some(display) = ensure_active_display(app, stage) {
        if let Err(error) = overlay::place_on_display(&window, stage, &display) {
            eprintln!("failed to place overlay on stage: {error}");
        }
    }
    if let Err(error) = window.set_ignore_cursor_events(true) {
        eprintln!("failed to enable click-through: {error}");
    }
    if let Err(error) = window.show() {
        eprintln!("failed to show overlay: {error}");
    }
}

fn release_overlay(app: &AppHandle) {
    {
        let runtime = app.state::<Runtime>();
        lock(&runtime.appearance).clear_page_ready();
        *lock(&runtime.active_display) = None;
    }
    if let Some(window) = overlay_window(app) {
        if let Err(error) = window.destroy() {
            eprintln!("failed to destroy the appearance surface: {error}");
        }
    }
}

fn persist_settings(runtime: &Runtime, settings: &Settings) {
    if let Err(error) = write_json(&settings_path(&runtime.data_dir), settings) {
        eprintln!("failed to persist settings: {error}");
    }
}

fn persist_timer(runtime: &Runtime, state: &TimerState) {
    if let Err(error) = write_json(&timer_state_path(&runtime.data_dir), state) {
        eprintln!("failed to persist timer state: {error}");
    }
}

fn persist_random(runtime: &Runtime, state: &RandomState) {
    if let Err(error) = write_json(&random_state_path(&runtime.data_dir), state) {
        eprintln!("failed to persist random state: {error}");
    }
}

pub(crate) fn persist_reminder(runtime: &Runtime, state: &ReminderState) {
    if let Err(error) = write_json(&reminder_state_path(&runtime.data_dir), state) {
        eprintln!("failed to persist reminder state: {error}");
        return;
    }
    *lock(&runtime.reminder_saved) = state.clone();
}

pub(crate) fn record_dropped_for_snooze(app: &AppHandle, trigger: &str) {
    record_visit(app, trigger, VisitOutcome::Dropped, "Snooze was on.");
}

fn record_visit(app: &AppHandle, trigger: &str, outcome: VisitOutcome, reason: &str) {
    let Some(runtime) = app.try_state::<Runtime>() else {
        return;
    };
    if !lock(&runtime.settings).is_onboarding_complete() {
        let action = lock(&runtime.appearance).consider_lead(false, true, None, false);
        drop(runtime);
        if matches!(action, LeadAction::Release) {
            release_overlay(app);
        }
        return;
    }
    let label = if trigger == personal::TRIGGER_PERSONAL {
        lock(&runtime.personal_visit_label).clone()
    } else {
        None
    };
    visits::record_labeled(
        &runtime.data_dir,
        trigger,
        outcome,
        reason,
        label.as_deref(),
    );
}

fn reminder_settings(settings: &Settings) -> ReminderSettings {
    settings.reminder_settings()
}

pub(crate) fn timer_snapshot(app: &AppHandle) -> TimerSnapshot {
    current_snapshot(app).timer
}

pub(crate) fn begin_visit_wait(app: &AppHandle, tx: mpsc::SyncSender<VisitReport>) {
    let runtime = app.state::<Runtime>();
    *lock(&runtime.visit_report) = Some(tx);
}

pub(crate) fn report_visit(app: &AppHandle, report: VisitReport) {
    let Some(runtime) = app.try_state::<Runtime>() else {
        return;
    };
    if !lock(&runtime.settings).is_onboarding_complete() {
        let action = lock(&runtime.appearance).consider_lead(false, true, None, false);
        drop(runtime);
        if matches!(action, LeadAction::Release) {
            release_overlay(app);
        }
        return;
    }
    let tx = lock(&runtime.visit_report).take();
    drop(runtime);
    if let Some(tx) = tx {
        let _ = tx.send(report);
    }
}

fn current_snapshot(app: &AppHandle) -> AppSnapshot {
    let runtime = app.state::<Runtime>();
    let timer = lock(&runtime.pomodoro).snapshot(Instant::now(), SystemTime::now());
    let settings = lock(&runtime.settings).clone();
    let random = lock(&runtime.random).snapshot(&settings);
    AppSnapshot {
        timer,
        random_enabled: random.enabled,
        random_presented_today: random.presented_today,
        random_daily_cap: random.daily_cap,
    }
}

fn emit_status(app: &AppHandle) {
    if let Err(error) = app.emit("pomodoro://status", current_snapshot(app)) {
        eprintln!("failed to emit pomodoro status: {error}");
    }
}

fn persist_and_refresh(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    persist_timer(&runtime, lock(&runtime.pomodoro).state());
    refresh_tray(app);
    emit_status(app);
}

enum VisitAttempt {
    Started,
    Missed,
    Rejected,
}

pub(crate) fn start_appearance(app: &AppHandle, trigger: &str) -> bool {
    matches!(
        start_appearance_at(app, trigger, false, Instant::now(), None),
        VisitAttempt::Started
    )
}

pub(crate) fn start_appearance_on_display(
    app: &AppHandle,
    trigger: &str,
    display_override: Option<&str>,
) -> Result<bool, String> {
    let stage = stage_for_trigger(trigger);
    let override_display = if let Some(selector) = display_override {
        Some(resolve_target_display(app, Some(selector))?.display)
    } else {
        None
    };
    if let Some(display) = override_display {
        let runtime = app.state::<Runtime>();
        if lock(&runtime.appearance).is_idle() {
            *lock(&runtime.active_display) = Some((stage, display));
        }
    }
    let attempt = start_appearance_with_stage(
        app,
        trigger,
        stage,
        false,
        Instant::now(),
        None,
        None,
    );
    Ok(matches!(attempt, VisitAttempt::Started))
}

fn start_appearance_at(
    app: &AppHandle,
    trigger: &str,
    count_random: bool,
    due: Instant,
    preview: Option<appearance::AppearancePreview>,
) -> VisitAttempt {
    start_appearance_with_reminder(app, trigger, count_random, due, preview, None)
}

fn start_appearance_with_reminder(
    app: &AppHandle,
    trigger: &str,
    count_random: bool,
    due: Instant,
    preview: Option<appearance::AppearancePreview>,
    reminder: Option<appearance::ReminderPayload>,
) -> VisitAttempt {
    let stage = stage_for_trigger(trigger);
    start_appearance_with_stage(app, trigger, stage, count_random, due, preview, reminder)
}

fn start_appearance_with_stage(
    app: &AppHandle,
    trigger: &str,
    stage: Stage,
    count_random: bool,
    due: Instant,
    preview: Option<appearance::AppearancePreview>,
    reminder: Option<appearance::ReminderPayload>,
) -> VisitAttempt {
    if frame_deadline_passed(due, Instant::now()) {
        record_miss(app, trigger);
        return VisitAttempt::Missed;
    }

    let runtime = app.state::<Runtime>();
    let character_id = if preview.is_some() {
        "preview".to_string()
    } else {
        lock(&runtime.character_id).clone()
    };
    let long_work = preview.is_none()
        && trigger == pomodoro::TRIGGER_WORK_COMPLETED
        && lock(&runtime.pomodoro).state().duration_minutes >= pomodoro::LONG_WORK_MINUTES;
    let begun = {
        let mut appearance = lock(&runtime.appearance);
        if let Some(preview) = preview {
            appearance.begin_preview_visit(
                trigger,
                stage,
                &character_id,
                due,
                count_random,
                long_work,
                preview,
            )
        } else {
            appearance.begin_visit_with_reminder(
                trigger,
                stage,
                &character_id,
                due,
                count_random,
                long_work,
                reminder,
            )
        }
    };
    drop(runtime);
    let Some(begun) = begun else {
        return VisitAttempt::Rejected;
    };

    show_started_visit(app, begun, due)
}

fn show_started_visit(
    app: &AppHandle,
    begun: appearance::BegunVisit,
    due: Instant,
) -> VisitAttempt {
    let trigger = begun.start.trigger.clone();
    if ensure_overlay(app).is_none() {
        eprintln!("the appearance surface was not created for {trigger}");
        let check = {
            let runtime = app.state::<Runtime>();
            let check = lock(&runtime.appearance).miss_unpresented();
            drop(runtime);
            check
        };
        apply_budget(app, check);
        return VisitAttempt::Missed;
    }
    show_overlay(app, begun.start.stage);
    refresh_tray(app);
    if begun.emit_now {
        emit_appearance_start(app, &begun.start);
    }
    arm_frame_budget(
        app.clone(),
        begun.start.appearance_id,
        due + FIRST_FRAME_BUDGET,
    );
    VisitAttempt::Started
}

/// Settings asks for this while its webview callback is still on the stack.
/// Creating the Appearance surface there deadlocks WebView2, so the surface
/// is created after the command has returned.
pub(crate) fn queue_preview_appearance(
    app: &AppHandle,
    preview: appearance::AppearancePreview,
) -> Result<(), String> {
    let due = Instant::now();
    let trigger = pomodoro::TRIGGER_TRAY_TEST;
    let stage = stage_for_trigger(trigger);
    let runtime = app.state::<Runtime>();
    let begun = lock(&runtime.appearance)
        .begin_preview_visit(trigger, stage, "preview", due, false, false, preview);
    drop(runtime);
    let Some(begun) = begun else {
        return Err(
            "A Character is already on the Stage. Send them on their way, then test again.".into(),
        );
    };
    let app = app.clone();
    std::thread::spawn(move || {
        let attempt = show_started_visit(&app, begun, due);
        if let Some(message) = preview_failure(attempt) {
            report_preview_failure(&app, &message);
        }
    });
    Ok(())
}

fn preview_failure(attempt: VisitAttempt) -> Option<String> {
    match attempt {
        VisitAttempt::Started | VisitAttempt::Rejected => None,
        VisitAttempt::Missed => Some(
            "The Appearance surface was not created. The choices on this form were not saved."
                .into(),
        ),
    }
}

pub(crate) fn report_preview_failure(app: &AppHandle, message: &str) {
    let runtime = app.state::<Runtime>();
    diag::append(&runtime.data_dir, message);
    drop(runtime);
    if let Err(error) = app.emit("settings://error", message) {
        eprintln!("failed to report the test Appearance: {error}");
    }
}

fn emit_appearance_start(app: &AppHandle, start: &appearance::AppearanceStart) {
    if let Err(error) = app.emit_to("main", "appearance://start", start) {
        eprintln!("failed to emit appearance start: {error}");
    }
}

fn arm_frame_budget(app: AppHandle, appearance_id: String, deadline: Instant) {
    let wait = deadline.saturating_duration_since(Instant::now());
    thread::spawn(move || {
        thread::sleep(wait);
        let app_for_expire = app.clone();
        let _ = app.run_on_main_thread(move || {
            expire_frame_budget(&app_for_expire, &appearance_id);
        });
    });
}

fn age_of_utc_ms(ms: i64) -> Duration {
    SystemTime::now()
        .duration_since(pomodoro::system_time_from_utc_ms(ms))
        .unwrap_or(Duration::ZERO)
}

fn due_instant(age: Duration) -> Instant {
    Instant::now().checked_sub(age).unwrap_or_else(Instant::now)
}

fn expire_frame_budget(app: &AppHandle, appearance_id: &str) {
    let check = {
        let Some(runtime) = app.try_state::<Runtime>() else {
            return;
        };
        let mut appearance = lock(&runtime.appearance);
        if appearance.appearance_id() != Some(appearance_id) {
            return;
        }
        appearance.poll_budget(Instant::now())
    };
    apply_budget(app, check);
}

fn apply_budget(app: &AppHandle, check: BudgetCheck) {
    if let BudgetCheck::Presented {
        trigger, elapsed, ..
    } = &check
    {
        let runtime = app.state::<Runtime>();
        diag::append(&runtime.data_dir, &first_frame_message(trigger, *elapsed));
        drop(runtime);
        record_visit(
            app,
            trigger,
            VisitOutcome::Presented,
            "The Character reached the Stage.",
        );
        report_visit(app, VisitReport::Appeared);
    }
    if check.counts_random_presentation() {
        let runtime = app.state::<Runtime>();
        lock(&runtime.random).record_presentation(true, Utc::now(), local_offset());
        persist_random(&runtime, lock(&runtime.random).state());
        drop(runtime);
        emit_status(app);
    }
    if let Some(trigger) = check.missed_trigger() {
        record_miss(app, trigger);
    }
}

fn record_miss(app: &AppHandle, trigger: &str) {
    report_visit(app, VisitReport::Missed);
    record_visit(
        app,
        trigger,
        VisitOutcome::Missed,
        "The Character was not on the Stage in time.",
    );
    let runtime = app.state::<Runtime>();
    diag::append(&runtime.data_dir, &missed_appearance_message(trigger));
    drop(runtime);
    release_overlay(app);
    character::apply_pending_package_ops(app);
    refresh_tray(app);
    emit_status(app);
    try_dispatch(app);
}

fn stage_for_trigger(trigger: &str) -> Stage {
    if trigger == TRIGGER_RANDOM {
        Stage::from_index(rand::thread_rng().gen_range(0..Stage::ALL.len()))
    } else {
        Stage::Right
    }
}

pub(crate) fn set_debug_character(app: &AppHandle, character_id: &str) {
    if !cfg!(debug_assertions) {
        return;
    }
    if character_id != TEST_CHARACTER_ID {
        return;
    }
    if let Err(error) = character::select_character_id(app, character_id) {
        eprintln!("failed to select debug character: {error}");
    }
}

pub(crate) fn send_away(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    let dropped = lock(&runtime.pomodoro).drop_pending();
    if dropped {
        persist_timer(&runtime, lock(&runtime.pomodoro).state());
    }

    let random_dismissed = lock(&runtime.appearance).active_trigger() == Some(TRIGGER_RANDOM);
    let cancel = lock(&runtime.appearance).try_send_away();
    let Some(cancel) = cancel else {
        if dropped {
            refresh_tray(app);
            emit_status(app);
        }
        return;
    };

    if random_dismissed {
        let settings = lock(&runtime.settings).clone();
        let now = Utc::now();
        lock(&runtime.random).on_random_dismissed(&settings, now, local_offset());
        persist_random(&runtime, lock(&runtime.random).state());
    }

    if let Err(error) = app.emit_to("main", "appearance://cancel", cancel.clone()) {
        eprintln!("failed to emit appearance cancel: {error}");
    }

    start_cancel_watchdog(app.clone(), cancel.appearance_id);
}

fn start_cancel_watchdog(app: AppHandle, appearance_id: String) {
    tauri::async_runtime::spawn_blocking(move || {
        thread::sleep(Duration::from_millis(CANCEL_WATCHDOG_MS));

        let Some(runtime) = app.try_state::<Runtime>() else {
            return;
        };
        let unfinished = {
            let appearance = lock(&runtime.appearance);
            if appearance.appearance_id() == Some(appearance_id.as_str())
                && !appearance.has_first_frame()
            {
                appearance.active_trigger().map(str::to_string)
            } else {
                None
            }
        };
        let should_hide = lock(&runtime.appearance).force_idle_if_cancelling(&appearance_id);
        drop(runtime);

        if should_hide {
            eprintln!("appearance {appearance_id} cancel watchdog released the overlay");
            if let Some(trigger) = unfinished {
                record_unpresented_visit(&app, &trigger, TerminalOutcome::Cancelled);
            }
            release_overlay(&app);
            character::apply_pending_package_ops(&app);
            try_dispatch(&app);
        }
    });
}

fn apply_terminal_report(
    app: &AppHandle,
    appearance_id: String,
    outcome: TerminalOutcome,
) -> Result<(), String> {
    let runtime = app.state::<Runtime>();
    let unfinished = {
        let appearance = lock(&runtime.appearance);
        if appearance.appearance_id() == Some(appearance_id.as_str()) && !appearance.has_first_frame()
        {
            appearance.active_trigger().map(str::to_string)
        } else {
            None
        }
    };
    let effect = lock(&runtime.appearance).report(&appearance_id, outcome);
    drop(runtime);
    if effect == TerminalEffect::ReturnedToIdle {
        if let Some(trigger) = unfinished {
            record_unpresented_visit(app, &trigger, outcome);
        }
        release_overlay(app);
        character::apply_pending_package_ops(app);
        try_dispatch(app);
    }
    Ok(())
}

fn record_unpresented_visit(app: &AppHandle, trigger: &str, outcome: TerminalOutcome) {
    let reason = match outcome {
        TerminalOutcome::Cancelled => "The visit ended before the Character reached the Stage.",
        TerminalOutcome::Failed => "The visit failed before the Character reached the Stage.",
        TerminalOutcome::Completed => "The Character was not on the Stage in time.",
    };
    record_visit(app, trigger, VisitOutcome::Missed, reason);
}

pub(crate) fn on_start_pause(app: &AppHandle) {
    match current_snapshot(app).timer.status {
        TimerStatus::Running => pause_timer(app),
        TimerStatus::Ready | TimerStatus::Paused => start_timer(app),
    };
}

pub(crate) fn start_timer(app: &AppHandle) -> bool {
    let runtime = app.state::<Runtime>();
    let settings = lock(&runtime.settings).clone();
    let started = lock(&runtime.pomodoro).start(&settings, Instant::now(), SystemTime::now());
    if started {
        persist_and_refresh(app);
        try_dispatch(app);
    }
    reconcile_lead(app);
    started
}

pub(crate) fn pause_timer(app: &AppHandle) -> bool {
    let runtime = app.state::<Runtime>();
    let paused = lock(&runtime.pomodoro).pause(Instant::now());
    if paused {
        persist_and_refresh(app);
    }
    reconcile_lead(app);
    paused
}

pub(crate) fn reset_timer(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    if lock(&runtime.pomodoro).reset() {
        persist_and_refresh(app);
    }
    reconcile_lead(app);
}

pub(crate) fn on_snooze_toggle(app: &AppHandle) {
    if current_snapshot(app).timer.snoozed {
        resume_appearances(app);
    } else {
        snooze_appearances(app);
    }
}

pub(crate) fn snooze_appearances(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    let pending = lock(&runtime.pomodoro)
        .state()
        .pending
        .as_ref()
        .map(|pending| pending.kind.trigger());
    let minutes = lock(&runtime.settings).snooze_minutes;
    lock(&runtime.pomodoro).snooze(minutes, SystemTime::now());
    persist_and_refresh(app);
    drop(runtime);
    if let Some(trigger) = pending {
        record_visit(app, trigger, VisitOutcome::Dropped, "Snooze was on.");
    }
    reconcile_lead(app);
}

pub(crate) fn resume_appearances(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    lock(&runtime.pomodoro).resume_appearances();
    persist_and_refresh(app);
    try_dispatch(app);
    reconcile_lead(app);
}

fn is_onboarding_complete(app: &AppHandle) -> bool {
    app.try_state::<Runtime>()
        .is_some_and(|runtime| lock(&runtime.settings).is_onboarding_complete())
}

fn try_dispatch(app: &AppHandle) {
    if !is_onboarding_complete(app) {
        return;
    }
    let runtime = app.state::<Runtime>();
    let idle = lock(&runtime.appearance).is_idle();
    let due_ms = lock(&runtime.pomodoro)
        .state()
        .pending
        .as_ref()
        .map(|pending| pending.accepted_at_utc_ms);
    let before = lock(&runtime.pomodoro).state().clone();
    let kind = lock(&runtime.pomodoro).take_dispatch(idle, SystemTime::now());
    if kind.is_some() || before != *lock(&runtime.pomodoro).state() {
        persist_timer(&runtime, lock(&runtime.pomodoro).state());
        refresh_tray(app);
        emit_status(app);
    }
    drop(runtime);
    if let Some(kind) = kind {
        let due = due_instant(due_ms.map(age_of_utc_ms).unwrap_or(Duration::ZERO));
        let _ = start_appearance_at(app, kind.trigger(), false, due, None);
    }
}

/// A random deadline still inside the first-frame budget keeps `due`.
/// One that already spent the budget is not a visit: roll the next deadline
/// and leave the presented count unchanged.
fn due_if_frame_budget_remains(
    schedule: &mut RandomSchedule,
    settings: &Settings,
    now_utc: DateTime<Utc>,
    offset: FixedOffset,
    due: Instant,
    noticed_at: Instant,
) -> Option<Instant> {
    if frame_deadline_passed(due, noticed_at) {
        schedule.accept_due(settings, now_utc, offset);
        None
    } else {
        Some(due)
    }
}

fn tick_random(app: &AppHandle) {
    if !is_onboarding_complete(app) {
        return;
    }
    let runtime = app.state::<Runtime>();
    let settings = lock(&runtime.settings).clone();
    let reminder_preparing = lock(&runtime.reminder).state().held_awaiting_surface;
    let (appearance_busy, work_running, snoozed) = {
        let appearance = lock(&runtime.appearance);
        let pomodoro = lock(&runtime.pomodoro);
        (
            !appearance.is_idle() || reminder_preparing,
            pomodoro.is_running_work(),
            pomodoro.snapshot(Instant::now(), SystemTime::now()).snoozed,
        )
    };
    let now = Utc::now();
    let offset = local_offset();
    let before = lock(&runtime.random).state().clone();
    let due = before
        .next_deadline_utc_ms
        .is_some_and(|deadline| now.timestamp_millis() >= deadline);
    let outcome = lock(&runtime.random).tick(
        &settings,
        now,
        offset,
        Constraints {
            appearance_busy,
            work_running,
            snoozed,
        },
    );
    let consumed = before.next_deadline_utc_ms != lock(&runtime.random).state().next_deadline_utc_ms;
    if due && outcome != RandomTick::Present && consumed && snoozed {
        record_visit(app, TRIGGER_RANDOM, VisitOutcome::Dropped, "Snooze was on.");
    }
    if outcome == RandomTick::Present {
        let due_ms = app
            .try_state::<Runtime>()
            .and_then(|runtime| lock(&runtime.random).state().next_deadline_utc_ms);
        let due = due_instant(due_ms.map(age_of_utc_ms).unwrap_or(Duration::ZERO));
        let visit_due = {
            let mut schedule = lock(&runtime.random);
            due_if_frame_budget_remains(&mut schedule, &settings, now, offset, due, Instant::now())
        };
        if let Some(due) = visit_due {
            let attempt = start_appearance_at(app, TRIGGER_RANDOM, true, due, None);
            if !matches!(attempt, VisitAttempt::Rejected) {
                let runtime = app.state::<Runtime>();
                let settings = lock(&runtime.settings).clone();
                lock(&runtime.random).accept_due(&settings, now, offset);
            }
        } else {
            record_miss(app, TRIGGER_RANDOM);
        }
    }
    if before != *lock(&runtime.random).state() {
        persist_random(&runtime, lock(&runtime.random).state());
        emit_status(app);
    }
}

fn tick(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    let before = lock(&runtime.pomodoro).state().clone();
    let outcome = lock(&runtime.pomodoro).tick(Instant::now(), SystemTime::now());
    if before != *lock(&runtime.pomodoro).state() {
        persist_timer(&runtime, lock(&runtime.pomodoro).state());
    }
    refresh_tray(app);
    emit_status(app);
    let has_pending = app
        .try_state::<Runtime>()
        .is_some_and(|runtime| lock(&runtime.pomodoro).state().pending.is_some());
    if !matches!(outcome, pomodoro::TickOutcome::None) || has_pending {
        try_dispatch(app);
    }
    if let TickOutcome::Completed(kind) = outcome {
        let snoozed = app.try_state::<Runtime>().is_some_and(|runtime| {
            lock(&runtime.pomodoro)
                .snapshot(Instant::now(), SystemTime::now())
                .snoozed
        });
        let pending = app
            .try_state::<Runtime>()
            .is_some_and(|runtime| lock(&runtime.pomodoro).state().pending.is_some());
        if snoozed && !pending {
            record_visit(app, kind.trigger(), VisitOutcome::Dropped, "Snooze was on.");
        }
    }
    tick_reminders(app, outcome);
    tick_random(app);
    reconcile_lead(app);
    reconcile_active_display(app);
}

fn tick_reminders(app: &AppHandle, pomodoro_outcome: TickOutcome) {
    if !is_onboarding_complete(app) {
        return;
    }
    let runtime = app.state::<Runtime>();
    let settings = reminder_settings(&lock(&runtime.settings));
    let (visit_on_stage, work_running, snoozed, pomodoro_waiting) = {
        let appearance = lock(&runtime.appearance);
        let pomodoro = lock(&runtime.pomodoro);
        (
            !appearance.is_idle(),
            pomodoro.is_running_work(),
            pomodoro.snapshot(Instant::now(), SystemTime::now()).snoozed,
            pomodoro.state().pending.is_some(),
        )
    };
    let break_completed = matches!(
        pomodoro_outcome,
        TickOutcome::Completed(CompletionKind::BreakCompleted)
    );
    let now = Utc::now();
    let since_last_input = activity::time_since_last_input();
    let personal = lock(&runtime.personal).reminders.clone();
    let result = lock(&runtime.reminder).tick(TickInput {
        now,
        since_last_input,
        work_running,
        break_completed,
        snoozed,
        visit_on_stage,
        pomodoro_waiting,
        settings,
        offset: local_offset(),
        personal,
    });
    let current = lock(&runtime.reminder).state().clone();
    if reminder_needs_persist(&lock(&runtime.reminder_saved), &current) {
        persist_reminder(&runtime, &current);
    }
    if !result.turned_off.is_empty() {
        let mut file = lock(&runtime.personal);
        for id in &result.turned_off {
            let _ = personal::set_enabled(&mut file, id, false);
        }
        if let Err(error) = personal::save(&runtime.data_dir, &file) {
            eprintln!("failed to persist Personal reminders: {error}");
        }
    }
    for record in &result.records {
        visits::record_labeled(
            &runtime.data_dir,
            record.trigger,
            record.outcome,
            record.reason,
            record.label.as_deref(),
        );
    }
    drop(runtime);
    match result.action {
        ReminderTick::None | ReminderTick::PrepareHeld => {}
        ReminderTick::Play { trigger, personal } => {
            if let Some(play) = &personal {
                if let Some(runtime) = app.try_state::<Runtime>() {
                    *lock(&runtime.personal_visit_label) = Some(play.text.clone());
                }
            }
            let reminder = personal.map(|play| appearance::ReminderPayload {
                text: play.text,
                due: play.due_clock,
                late: play.late,
            });
            let _ = start_appearance_with_reminder(
                app,
                trigger,
                false,
                Instant::now(),
                None,
                reminder,
            );
        }
    }
}

fn reconcile_lead(app: &AppHandle) {
    let Some(runtime) = app.try_state::<Runtime>() else {
        return;
    };
    if !lock(&runtime.settings).is_onboarding_complete() {
        let action = lock(&runtime.appearance).consider_lead(false, true, None, false);
        drop(runtime);
        if matches!(action, LeadAction::Release) {
            release_overlay(app);
        }
        return;
    }
    let (running, work_running, snoozed, remaining) = {
        let pomodoro = lock(&runtime.pomodoro);
        let now = Instant::now();
        let snoozed = pomodoro.snapshot(now, SystemTime::now()).snoozed;
        (
            pomodoro.is_running(),
            pomodoro.is_running_work(),
            snoozed,
            pomodoro
                .remaining_ms(now)
                .map(|ms| Duration::from_millis(ms.max(0) as u64)),
        )
    };
    let settings = lock(&runtime.settings).clone();
    let random_hold = lock(&runtime.random).wants_surface_lead(
        &settings,
        Utc::now(),
        local_offset(),
        chrono::Duration::milliseconds(SURFACE_LEAD.as_millis() as i64),
        work_running,
        snoozed,
    );
    let reminder_hold = {
        let reminder_settings = reminder_settings(&settings);
        let since_last_input = activity::time_since_last_input();
        let away = is_away(since_last_input, reminder_settings.away_minutes);
        let personal = lock(&runtime.personal).reminders.clone();
        lock(&runtime.reminder).wants_surface_lead(
            &reminder_settings,
            Utc::now(),
            chrono::Duration::milliseconds(SURFACE_LEAD.as_millis() as i64),
            snoozed,
            away,
            work_running,
            &personal,
        )
    };
    let action = lock(&runtime.appearance).consider_lead(
        running,
        snoozed,
        remaining,
        random_hold || reminder_hold,
    );
    drop(runtime);
    match action {
        LeadAction::Prepare => prepare_overlay(app),
        LeadAction::Release => release_overlay(app),
        LeadAction::Leave => {}
    }
}

fn prepare_overlay(app: &AppHandle) {
    let Some(window) = ensure_overlay(app) else {
        if let Some(runtime) = app.try_state::<Runtime>() {
            lock(&runtime.appearance).cancel_prewarm();
        }
        return;
    };
    if let Err(error) = window.set_ignore_cursor_events(true) {
        eprintln!("failed to enable click-through: {error}");
    }
    if let Err(error) = window.hide() {
        eprintln!("failed to keep the appearance surface hidden: {error}");
    }
}

fn spawn_ticker(app: AppHandle) {
    thread::spawn(move || loop {
        let running = app
            .try_state::<Runtime>()
            .map(|runtime| lock(&runtime.pomodoro).is_running())
            .unwrap_or(false);
        thread::sleep(Duration::from_millis(if running { 250 } else { 1_000 }));
        let tick_app = app.clone();
        let _ = app.run_on_main_thread(move || tick(&tick_app));
    });
}

#[tauri::command]
fn trigger_test_appearance(app: AppHandle) -> Result<(), String> {
    let app_handle = app.clone();
    std::thread::spawn(move || {
        let _ = start_appearance(&app_handle, pomodoro::TRIGGER_TRAY_TEST);
    });
    Ok(())
}

fn create_settings_window(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    let builder = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Aside settings")
        .inner_size(860.0, 680.0)
        .min_inner_size(680.0, 540.0)
        .resizable(true)
        .maximizable(true)
        .visible(false)
        .focused(false)
        .skip_taskbar(true);

    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);

    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);

    builder.build()
}

fn reveal_settings(app: &AppHandle) {
    let Some(window) = app.get_webview_window("settings") else {
        return;
    };
    let _ = window.set_skip_taskbar(false);
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

fn reset_settings_window_state(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    *lock(&runtime.settings_ready) = false;
    *lock(&runtime.settings_open_requested) = false;
}

pub(crate) fn reveal_on_launch(app: &AppHandle) {
    if !is_onboarding_complete(app) {
        open_onboarding_window(app);
    } else {
        open_settings(app);
    }
}

pub(crate) fn open_settings(app: &AppHandle) {
    if app.get_webview_window("settings").is_none() {
        let runtime = app.state::<Runtime>();
        *lock(&runtime.settings_ready) = false;
        if let Err(error) = create_settings_window(app) {
            eprintln!("failed to open settings: {error}");
            return;
        }
    }

    let runtime = app.state::<Runtime>();
    if *lock(&runtime.settings_ready) {
        reveal_settings(app);
    } else {
        *lock(&runtime.settings_open_requested) = true;
    }
}

fn create_onboarding_window(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    let builder = WebviewWindowBuilder::new(
        app,
        "onboarding",
        WebviewUrl::App("onboarding.html".into()),
    )
    .title("Welcome to Aside")
    .inner_size(720.0, 620.0)
    .min_inner_size(640.0, 540.0)
    .center()
    .resizable(true)
    .maximizable(false)
    .visible(false)
    .focused(false)
    .skip_taskbar(true);

    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);

    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);

    builder.build()
}

fn reveal_onboarding(app: &AppHandle) {
    let Some(window) = app.get_webview_window("onboarding") else {
        return;
    };
    let _ = window.set_skip_taskbar(false);
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

fn reset_onboarding_window_state(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    *lock(&runtime.onboarding_ready) = false;
    *lock(&runtime.onboarding_open_requested) = false;
}

pub(crate) fn open_onboarding_window(app: &AppHandle) {
    if app.get_webview_window("onboarding").is_none() {
        let runtime = app.state::<Runtime>();
        *lock(&runtime.onboarding_ready) = false;
        if let Err(error) = create_onboarding_window(app) {
            eprintln!("failed to open onboarding: {error}");
            return;
        }
    }

    let runtime = app.state::<Runtime>();
    if *lock(&runtime.onboarding_ready) {
        reveal_onboarding(app);
    } else {
        *lock(&runtime.onboarding_open_requested) = true;
    }
}

fn mark_onboarding_complete(app: &AppHandle) -> Settings {
    let next = {
        let runtime = app.state::<Runtime>();
        let mut settings = lock(&runtime.settings).clone();
        settings.mark_onboarding_complete(Utc::now().to_rfc3339());
        settings
    };
    apply_settings(app, next.clone());
    try_dispatch(app);
    reconcile_lead(app);
    next
}

fn load_settings(data_dir: &std::path::Path) -> Settings {
    Settings::parse_or_default(persist::read_json(&settings_path(data_dir)))
}

fn load_pomodoro(data_dir: &std::path::Path) -> Pomodoro {
    let state = persist::read_json(&timer_state_path(data_dir)).unwrap_or_default();
    Pomodoro::from_saved(state, Instant::now(), SystemTime::now())
}

fn load_random(data_dir: &std::path::Path, settings: &Settings) -> RandomSchedule {
    let state = persist::read_json(&random_state_path(data_dir)).unwrap_or_default();
    let mut schedule = RandomSchedule::from_saved(state);
    schedule.ensure_scheduled(settings, Utc::now(), local_offset());
    schedule
}

fn load_reminder(data_dir: &std::path::Path) -> ReminderSchedule {
    let state = persist::read_json(&reminder_state_path(data_dir)).unwrap_or_default();
    ReminderSchedule::from_saved(state)
}

#[tauri::command]
fn overlay_ready(app: AppHandle) {
    let start = {
        let runtime = app.state::<Runtime>();
        let start = lock(&runtime.appearance).note_page_ready();
        start
    };
    if let Some(start) = start {
        let stage = start.stage;
        show_overlay(&app, stage);
        emit_appearance_start(&app, &start);
    }
    try_dispatch(&app);
}

#[tauri::command]
fn appearance_frame_presented(appearance_id: String, app: AppHandle) {
    let check = {
        let runtime = app.state::<Runtime>();
        let check = lock(&runtime.appearance).note_first_frame(&appearance_id, Instant::now());
        check
    };
    apply_budget(&app, check);
}

#[tauri::command]
fn appearance_completed(appearance_id: String, app: AppHandle) -> Result<(), String> {
    apply_terminal_report(&app, appearance_id, TerminalOutcome::Completed)
}

#[tauri::command]
fn appearance_cancelled(appearance_id: String, app: AppHandle) -> Result<(), String> {
    apply_terminal_report(&app, appearance_id, TerminalOutcome::Cancelled)
}

#[tauri::command]
fn appearance_failed(appearance_id: String, message: String, app: AppHandle) -> Result<(), String> {
    eprintln!("appearance {appearance_id} failed: {message}");
    let runtime = app.state::<Runtime>();
    diag::append(
        &runtime.data_dir,
        &format!("Appearance {appearance_id} failed. {message}"),
    );
    drop(runtime);
    apply_terminal_report(&app, appearance_id, TerminalOutcome::Failed)
}

#[tauri::command]
fn get_settings(runtime: State<Runtime>) -> Settings {
    lock(&runtime.settings).clone()
}

#[tauri::command]
fn get_displays(app: AppHandle) -> Result<Vec<overlay::DisplayInfo>, String> {
    overlay::list_displays(&app).map_err(|error| error.to_string())
}

#[tauri::command]
fn save_settings(input: SettingsInput, app: AppHandle) -> Result<Settings, String> {
    let settings = {
        let runtime = app.state::<Runtime>();
        let next = lock(&runtime.settings).apply_input(input)?;
        next
    };
    apply_settings(&app, settings.clone());
    Ok(settings)
}

pub(crate) fn apply_settings(app: &AppHandle, settings: Settings) {
    let runtime = app.state::<Runtime>();
    *lock(&runtime.settings) = settings.clone();
    persist_settings(&runtime, &settings);
    let now = Utc::now();
    lock(&runtime.random).ensure_scheduled(&settings, now, local_offset());
    persist_random(&runtime, lock(&runtime.random).state());
    drop(runtime);
    let _ = app.emit("settings://changed", &settings);
    refresh_tray(app);
    emit_status(app);
}

#[tauri::command]
async fn open_onboarding(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        open_onboarding_window(&app);
    })
    .await;
}

#[tauri::command]
async fn open_settings_window(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        open_settings(&app);
    })
    .await;
}

#[tauri::command]
fn complete_onboarding(app: AppHandle) -> Settings {
    mark_onboarding_complete(&app)
}

#[tauri::command]
fn onboarding_ready(app: AppHandle) {
    let runtime = app.state::<Runtime>();
    *lock(&runtime.onboarding_ready) = true;
    let should_show = *lock(&runtime.onboarding_open_requested);
    if should_show {
        *lock(&runtime.onboarding_open_requested) = false;
        drop(runtime);
        reveal_onboarding(&app);
    }
}

#[tauri::command]
fn get_timer_snapshot(app: AppHandle) -> AppSnapshot {
    current_snapshot(&app)
}

#[tauri::command]
fn settings_ready(app: AppHandle) {
    let runtime = app.state::<Runtime>();
    *lock(&runtime.settings_ready) = true;
    let should_show = *lock(&runtime.settings_open_requested);
    if should_show {
        *lock(&runtime.settings_open_requested) = false;
        reveal_settings(&app);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let characters_root = character::prepare_characters_dir(&data_dir);
            if let Err(error) = app
                .asset_protocol_scope()
                .allow_directory(&characters_root, true)
            {
                eprintln!("failed to scope the asset protocol to managed characters: {error}");
            }

            let settings = load_settings(&data_dir);
            let start_hidden = settings.start_hidden;
            let needs_onboarding = !settings.is_onboarding_complete();
            let launch_mode = control::launch_mode();
            let launch_display_override = control::launch_display_override();
            let suppress_onboarding = matches!(launch_mode, control::LaunchMode::Background);
            let pomodoro = load_pomodoro(&data_dir);
            let random = load_random(&data_dir, &settings);
            let reminder = load_reminder(&data_dir);
            let personal = personal::load(&data_dir);
            let character_state = character::load_state(&character_state_path(&data_dir));

            app.manage(Runtime {
                appearance: Mutex::new(AppearanceSession::new()),
                pomodoro: Mutex::new(pomodoro),
                random: Mutex::new(random),
                reminder: Mutex::new(reminder),
                reminder_saved: Mutex::new(ReminderState::default()),
                personal: Mutex::new(personal),
                settings: Mutex::new(settings),
                data_dir: data_dir.clone(),
                tray: Mutex::new(None),
                settings_ready: Mutex::new(false),
                settings_open_requested: Mutex::new(false),
                onboarding_ready: Mutex::new(false),
                onboarding_open_requested: Mutex::new(false),
                character_id: Mutex::new(character_state.selected_id.clone()),
                character_state: Mutex::new(character_state),
                pending_package_op: Mutex::new(None),
                package_lock: Mutex::new(()),
                visit_report: Mutex::new(None),
                personal_visit_label: Mutex::new(None),
                session_display_override: Mutex::new(launch_display_override),
                active_display: Mutex::new(None),
            });

            let runtime = app.state::<Runtime>();
            persist_timer(&runtime, lock(&runtime.pomodoro).state());
            persist_settings(&runtime, &lock(&runtime.settings));
            persist_random(&runtime, lock(&runtime.random).state());
            persist_reminder(&runtime, lock(&runtime.reminder).state());
            *lock(&runtime.reminder_saved) = lock(&runtime.reminder).state().clone();
            if let Err(error) = personal::save(&runtime.data_dir, &lock(&runtime.personal)) {
                eprintln!("failed to persist Personal reminders: {error}");
            }
            let character_state = lock(&runtime.character_state).clone();
            write_json(&character_state_path(&runtime.data_dir), &character_state)
                .unwrap_or_else(|error| eprintln!("failed to persist character state: {error}"));

            let tray = tray::build_tray(app)?;
            *lock(&runtime.tray) = Some(tray);
            drop(runtime);
            let _ = character::sync_selected_character(app.handle());

            refresh_tray(app.handle());
            spawn_ticker(app.handle().clone());
            diag::append(&data_dir, "Aside started.");
            control::install(app.handle());
            if let Some(window) = app.get_webview_window("main") {
                if let Err(error) = window.destroy() {
                    eprintln!("failed to release the startup Appearance surface: {error}");
                }
            }
            try_dispatch(app.handle());
            reconcile_lead(app.handle());
            if needs_onboarding && !suppress_onboarding {
                open_onboarding_window(app.handle());
            } else if control::should_open_settings_on_launch(launch_mode, start_hidden) {
                open_settings(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            overlay_ready,
            appearance_frame_presented,
            appearance_completed,
            appearance_cancelled,
            appearance_failed,
            get_settings,
            save_settings,
            get_displays,
            get_timer_snapshot,
            settings_ready,
            onboarding_ready,
            open_onboarding,
            open_settings_window,
            complete_onboarding,
            trigger_test_appearance,
            character::get_character_inventory,
            character::import_character,
            character::reload_character,
            character::remove_character,
            character::set_character_enabled,
            character::select_character,
            character::reveal_character,
            character::open_package_format_docs,
            character::resolve_character,
            character::list_glb_clips,
            character::author_character,
            character::test_authored_appearance,
            catalog::get_line_catalog_additions,
            catalog::add_line_catalog_sentence,
            catalog::update_line_catalog_sentence,
            catalog::remove_line_catalog_sentence,
            diag::export_diagnostic_log,
            diag::open_release_notes,
            diag::open_about_link,
            visits::get_recent_visits,
            visits::get_recent_visits_page,
            personal::list_personal_reminders,
            personal::add_personal_reminder,
            personal::update_personal_reminder,
            personal::set_personal_reminder_enabled,
            personal::remove_personal_reminder,
            cli::get_skill_status,
            cli::install_aside_skill,
            cli::get_cli_status,
            cli::install_aside_cli,
            autostart::get_autostart_status,
            autostart::set_autostart_enabled
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| match event {
        RunEvent::ExitRequested { api, code, .. } => {
            if let Some(runtime) = app_handle.try_state::<Runtime>() {
                persist_reminder(&runtime, lock(&runtime.reminder).state());
            }
            if code.is_none() {
                api.prevent_exit();
            }
        }
        RunEvent::WindowEvent { label, event, .. } => match (label.as_str(), event) {
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                send_away(app_handle);
            }
            ("main", WindowEvent::ScaleFactorChanged { .. }) => {
                reconcile_overlay_placement(app_handle);
            }
            ("main", WindowEvent::Destroyed) => {
                if app_handle.get_webview_window("main").is_none() {
                    if let Some(runtime) = app_handle.try_state::<Runtime>() {
                        lock(&runtime.appearance).on_surface_destroyed();
                        *lock(&runtime.active_display) = None;
                    }
                }
            }
            ("settings", WindowEvent::Destroyed) => {
                reset_settings_window_state(app_handle);
            }
            ("onboarding", WindowEvent::CloseRequested { .. }) => {
                if !is_onboarding_complete(app_handle) {
                    let _ = mark_onboarding_complete(app_handle);
                }
            }
            ("onboarding", WindowEvent::Destroyed) => {
                reset_onboarding_window_state(app_handle);
            }
            _ => {}
        },
        _ => {}
    });
}
