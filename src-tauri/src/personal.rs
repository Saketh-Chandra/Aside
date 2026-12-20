//! Personal reminders: the person's own text at a local date and time.
//!
//! Pure definitions and the next due time. The Reminder tick in `reminder.rs`
//! decides when a due visit plays, holds, or drops.

use std::path::Path;

use chrono::{
    DateTime, Datelike, Duration, FixedOffset, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone,
    Timelike, Utc, Weekday,
};
use serde::{Deserialize, Serialize};

use tauri::{AppHandle, Manager};

use crate::persist::{self, PersistError};

pub const REMINDERS_SCHEMA_VERSION: u32 = 1;
pub const MAX_TEXT_CHARS: usize = 80;
pub const TRIGGER_PERSONAL: &str = "reminder.personal";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RepeatKind {
    Once,
    Daily,
    Weekdays,
    Weekly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repeat {
    pub kind: RepeatKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalReminder {
    pub id: String,
    pub text: String,
    pub enabled: bool,
    #[serde(default = "default_show_during_work")]
    pub show_during_work: bool,
    pub hour: u32,
    pub minute: u32,
    pub repeat: Repeat,
}

fn default_show_during_work() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalRemindersFile {
    pub schema_version: u32,
    pub reminders: Vec<PersonalReminder>,
}

impl Default for PersonalRemindersFile {
    fn default() -> Self {
        Self {
            schema_version: REMINDERS_SCHEMA_VERSION,
            reminders: Vec::new(),
        }
    }
}

impl PersonalRemindersFile {
    pub fn validated_or_default(self) -> Self {
        if self.schema_version != REMINDERS_SCHEMA_VERSION {
            return Self::default();
        }
        let reminders = self
            .reminders
            .into_iter()
            .filter(|reminder| validate_reminder(reminder).is_ok())
            .collect();
        Self {
            schema_version: REMINDERS_SCHEMA_VERSION,
            reminders,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalReminderInput {
    pub text: String,
    pub hour: u32,
    pub minute: u32,
    pub repeat: Repeat,
    #[serde(default = "default_show_during_work")]
    pub show_during_work: bool,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: &str, message: impl Into<String>) -> Self {
        Self {
            field: field.to_string(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for FieldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Current local offset from UTC. Tests pass a fixed offset instead.
pub fn local_offset() -> FixedOffset {
    *Local::now().offset()
}

pub fn to_local(utc: DateTime<Utc>, offset: FixedOffset) -> DateTime<FixedOffset> {
    utc.with_timezone(&offset)
}

pub fn from_local(
    date: NaiveDate,
    hour: u32,
    minute: u32,
    offset: FixedOffset,
) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::new(date, NaiveTime::from_hms_opt(hour, minute, 0)?);
    offset
        .from_local_datetime(&naive)
        .single()
        .map(|local| local.with_timezone(&Utc))
}

pub fn format_due_clock(utc: DateTime<Utc>, offset: FixedOffset) -> String {
    let local = to_local(utc, offset);
    let hour = local.hour();
    let minute = local.minute();
    let (hour12, suffix) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{hour12}:{minute:02} {suffix}")
}

pub fn schedule_summary(reminder: &PersonalReminder) -> String {
    let clock = format_clock(reminder.hour, reminder.minute);
    match reminder.repeat.kind {
        RepeatKind::Once => {
            let date = reminder.repeat.date.as_deref().unwrap_or("");
            format!("Once on {date} at {clock}")
        }
        RepeatKind::Daily => format!("Daily at {clock}"),
        RepeatKind::Weekdays => format!("Weekdays at {clock}"),
        RepeatKind::Weekly => {
            let days = reminder
                .repeat
                .days
                .iter()
                .map(|day| weekday_label(day))
                .collect::<Vec<_>>()
                .join(", ");
            format!("Weekly on {days} at {clock}")
        }
    }
}

fn format_clock(hour: u32, minute: u32) -> String {
    let (hour12, suffix) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{hour12}:{minute:02} {suffix}")
}

fn weekday_label(day: &str) -> &'static str {
    match day {
        "mon" => "Mon",
        "tue" => "Tue",
        "wed" => "Wed",
        "thu" => "Thu",
        "fri" => "Fri",
        "sat" => "Sat",
        "sun" => "Sun",
        _ => "day",
    }
}

pub fn parse_weekday(name: &str) -> Option<Weekday> {
    match name {
        "mon" => Some(Weekday::Mon),
        "tue" => Some(Weekday::Tue),
        "wed" => Some(Weekday::Wed),
        "thu" => Some(Weekday::Thu),
        "fri" => Some(Weekday::Fri),
        "sat" => Some(Weekday::Sat),
        "sun" => Some(Weekday::Sun),
        _ => None,
    }
}

pub fn weekday_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "mon",
        Weekday::Tue => "tue",
        Weekday::Wed => "wed",
        Weekday::Thu => "thu",
        Weekday::Fri => "fri",
        Weekday::Sat => "sat",
        Weekday::Sun => "sun",
    }
}

pub fn validate_text(text: &str) -> Result<String, FieldError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(FieldError::new("text", "Write the reminder."));
    }
    if trimmed.chars().count() > MAX_TEXT_CHARS {
        return Err(FieldError::new(
            "text",
            "Keep the reminder to 80 characters.",
        ));
    }
    Ok(trimmed.to_string())
}

pub fn validate_time(hour: u32, minute: u32) -> Result<(), FieldError> {
    if hour > 23 || minute > 59 {
        return Err(FieldError::new("time", "Choose a time."));
    }
    Ok(())
}

pub fn validate_repeat(repeat: &Repeat) -> Result<Repeat, FieldError> {
    match repeat.kind {
        RepeatKind::Once => {
            let Some(date) = repeat.date.as_deref() else {
                return Err(FieldError::new("date", "Choose a date."));
            };
            NaiveDate::parse_from_str(date, "%Y-%m-%d")
                .map_err(|_| FieldError::new("date", "Choose a date."))?;
            Ok(Repeat {
                kind: RepeatKind::Once,
                date: Some(date.to_string()),
                days: Vec::new(),
            })
        }
        RepeatKind::Daily => Ok(Repeat {
            kind: RepeatKind::Daily,
            date: None,
            days: Vec::new(),
        }),
        RepeatKind::Weekdays => Ok(Repeat {
            kind: RepeatKind::Weekdays,
            date: None,
            days: Vec::new(),
        }),
        RepeatKind::Weekly => {
            if repeat.days.is_empty() {
                return Err(FieldError::new("days", "Choose at least one day."));
            }
            let mut days = Vec::new();
            for day in &repeat.days {
                let weekday = parse_weekday(day)
                    .ok_or_else(|| FieldError::new("days", "Choose days of the week."))?;
                let name = weekday_name(weekday).to_string();
                if !days.contains(&name) {
                    days.push(name);
                }
            }
            days.sort_by_key(|day| parse_weekday(day).map(|weekday| weekday.num_days_from_monday()));
            Ok(Repeat {
                kind: RepeatKind::Weekly,
                date: None,
                days,
            })
        }
    }
}

pub fn validate_input(input: &PersonalReminderInput) -> Result<PersonalReminderInput, FieldError> {
    let text = validate_text(&input.text)?;
    validate_time(input.hour, input.minute)?;
    let repeat = validate_repeat(&input.repeat)?;
    Ok(PersonalReminderInput {
        text,
        hour: input.hour,
        minute: input.minute,
        repeat,
        show_during_work: input.show_during_work,
        enabled: input.enabled,
    })
}

fn validate_reminder(reminder: &PersonalReminder) -> Result<(), FieldError> {
    validate_text(&reminder.text)?;
    validate_time(reminder.hour, reminder.minute)?;
    validate_repeat(&reminder.repeat)?;
    if reminder.id.trim().is_empty() {
        return Err(FieldError::new("id", "The reminder needs an id."));
    }
    Ok(())
}

pub fn new_id() -> String {
    format!(
        "{:x}{:x}",
        Utc::now().timestamp_millis(),
        rand::random::<u32>()
    )
}

/// Next occurrence strictly after `after`, in local wall-clock time.
pub fn next_due_after(
    reminder: &PersonalReminder,
    after: DateTime<Utc>,
    offset: FixedOffset,
) -> Option<DateTime<Utc>> {
    if !reminder.enabled {
        return None;
    }
    next_due_after_including_disabled(reminder, after, offset)
}

pub fn next_due_after_including_disabled(
    reminder: &PersonalReminder,
    after: DateTime<Utc>,
    offset: FixedOffset,
) -> Option<DateTime<Utc>> {
    let local_after = to_local(after, offset);
    match reminder.repeat.kind {
        RepeatKind::Once => {
            let date = NaiveDate::parse_from_str(reminder.repeat.date.as_deref()?, "%Y-%m-%d").ok()?;
            let due = from_local(date, reminder.hour, reminder.minute, offset)?;
            (due > after).then_some(due)
        }
        RepeatKind::Daily => next_matching_day(reminder, local_after, offset, |_| true),
        RepeatKind::Weekdays => next_matching_day(reminder, local_after, offset, |day| {
            matches!(
                day,
                Weekday::Mon | Weekday::Tue | Weekday::Wed | Weekday::Thu | Weekday::Fri
            )
        }),
        RepeatKind::Weekly => {
            let days: Vec<Weekday> = reminder
                .repeat
                .days
                .iter()
                .filter_map(|day| parse_weekday(day))
                .collect();
            if days.is_empty() {
                return None;
            }
            next_matching_day(reminder, local_after, offset, |day| days.contains(&day))
        }
    }
}

fn next_matching_day(
    reminder: &PersonalReminder,
    local_after: DateTime<FixedOffset>,
    offset: FixedOffset,
    matches: impl Fn(Weekday) -> bool,
) -> Option<DateTime<Utc>> {
    let mut date = local_after.date_naive();
    for _ in 0..8 {
        if matches(date.weekday()) {
            if let Some(due) = from_local(date, reminder.hour, reminder.minute, offset) {
                if due > local_after.with_timezone(&Utc) {
                    return Some(due);
                }
            }
        }
        date += Duration::days(1);
    }
    None
}

/// Latest occurrence at or before `now`, if the reminder has one.
pub fn latest_due_at_or_before(
    reminder: &PersonalReminder,
    now: DateTime<Utc>,
    offset: FixedOffset,
) -> Option<DateTime<Utc>> {
    let start = now - Duration::days(8);
    let mut cursor = start;
    let mut latest = None;
    while let Some(due) = next_due_after_including_disabled(reminder, cursor, offset) {
        if due > now {
            break;
        }
        latest = Some(due);
        cursor = due;
    }
    latest
}

pub fn load(data_dir: &Path) -> PersonalRemindersFile {
    match persist::read_json(&persist::reminders_path(data_dir)) {
        Ok(file) => {
            let file: PersonalRemindersFile = file;
            file.validated_or_default()
        }
        Err(PersistError::Io(_)) | Err(PersistError::Json(_)) => PersonalRemindersFile::default(),
    }
}

pub fn save(data_dir: &Path, file: &PersonalRemindersFile) -> Result<(), PersistError> {
    persist::write_json(&persist::reminders_path(data_dir), file)
}

pub fn add(
    file: &mut PersonalRemindersFile,
    input: PersonalReminderInput,
) -> Result<PersonalReminder, FieldError> {
    let input = validate_input(&input)?;
    let reminder = PersonalReminder {
        id: new_id(),
        text: input.text,
        enabled: input.enabled,
        show_during_work: input.show_during_work,
        hour: input.hour,
        minute: input.minute,
        repeat: input.repeat,
    };
    file.reminders.push(reminder.clone());
    Ok(reminder)
}

pub fn update(
    file: &mut PersonalRemindersFile,
    id: &str,
    input: PersonalReminderInput,
) -> Result<PersonalReminder, FieldError> {
    let input = validate_input(&input)?;
    let reminder = file
        .reminders
        .iter_mut()
        .find(|reminder| reminder.id == id)
        .ok_or_else(|| FieldError::new("id", "That Personal reminder is gone."))?;
    reminder.text = input.text;
    reminder.enabled = input.enabled;
    reminder.show_during_work = input.show_during_work;
    reminder.hour = input.hour;
    reminder.minute = input.minute;
    reminder.repeat = input.repeat;
    Ok(reminder.clone())
}

pub fn set_enabled(
    file: &mut PersonalRemindersFile,
    id: &str,
    enabled: bool,
) -> Result<PersonalReminder, FieldError> {
    let reminder = file
        .reminders
        .iter_mut()
        .find(|reminder| reminder.id == id)
        .ok_or_else(|| FieldError::new("id", "That Personal reminder is gone."))?;
    reminder.enabled = enabled;
    Ok(reminder.clone())
}

pub fn remove(file: &mut PersonalRemindersFile, id: &str) -> Result<PersonalReminder, FieldError> {
    let index = file
        .reminders
        .iter()
        .position(|reminder| reminder.id == id)
        .ok_or_else(|| FieldError::new("id", "That Personal reminder is gone."))?;
    Ok(file.reminders.remove(index))
}

pub fn find<'a>(file: &'a PersonalRemindersFile, id: &str) -> Option<&'a PersonalReminder> {
    file.reminders.iter().find(|reminder| reminder.id == id)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalReminderView {
    pub id: String,
    pub text: String,
    pub enabled: bool,
    pub show_during_work: bool,
    pub hour: u32,
    pub minute: u32,
    pub repeat: Repeat,
    pub summary: String,
}

impl From<&PersonalReminder> for PersonalReminderView {
    fn from(reminder: &PersonalReminder) -> Self {
        Self {
            id: reminder.id.clone(),
            text: reminder.text.clone(),
            enabled: reminder.enabled,
            show_during_work: reminder.show_during_work,
            hour: reminder.hour,
            minute: reminder.minute,
            repeat: reminder.repeat.clone(),
            summary: schedule_summary(reminder),
        }
    }
}

pub fn views(file: &PersonalRemindersFile) -> Vec<PersonalReminderView> {
    file.reminders.iter().map(PersonalReminderView::from).collect()
}

fn persist_file(data_dir: &Path, file: &PersonalRemindersFile) -> Result<(), String> {
    save(data_dir, file).map_err(|error| error.to_string())
}

fn persist_forgotten(runtime: &crate::Runtime, id: &str) {
    let mut schedule = crate::lock(&runtime.reminder);
    schedule.forget_personal(id);
    crate::persist_reminder(runtime, schedule.state());
}

pub(crate) fn apply_add(
    runtime: &crate::Runtime,
    input: PersonalReminderInput,
) -> Result<PersonalReminderView, FieldError> {
    let reminder = {
        let mut file = crate::lock(&runtime.personal);
        let reminder = add(&mut file, input)?;
        persist_file(&runtime.data_dir, &file).map_err(|message| FieldError::new("text", message))?;
        reminder
    };
    Ok(PersonalReminderView::from(&reminder))
}

pub(crate) fn apply_update(
    runtime: &crate::Runtime,
    id: &str,
    input: PersonalReminderInput,
) -> Result<PersonalReminderView, FieldError> {
    let reminder = {
        let mut file = crate::lock(&runtime.personal);
        let reminder = update(&mut file, id, input)?;
        persist_file(&runtime.data_dir, &file).map_err(|message| FieldError::new("text", message))?;
        reminder
    };
    persist_forgotten(runtime, id);
    Ok(PersonalReminderView::from(&reminder))
}

pub(crate) fn apply_enabled(
    runtime: &crate::Runtime,
    id: &str,
    enabled: bool,
) -> Result<PersonalReminderView, FieldError> {
    let reminder = {
        let mut file = crate::lock(&runtime.personal);
        let reminder = set_enabled(&mut file, id, enabled)?;
        persist_file(&runtime.data_dir, &file).map_err(|message| FieldError::new("id", message))?;
        reminder
    };
    if !enabled {
        persist_forgotten(runtime, id);
    }
    Ok(PersonalReminderView::from(&reminder))
}

pub(crate) fn apply_remove(
    runtime: &crate::Runtime,
    id: &str,
) -> Result<PersonalReminderView, FieldError> {
    let reminder = {
        let mut file = crate::lock(&runtime.personal);
        let reminder = remove(&mut file, id)?;
        persist_file(&runtime.data_dir, &file).map_err(|message| FieldError::new("id", message))?;
        reminder
    };
    persist_forgotten(runtime, id);
    Ok(PersonalReminderView::from(&reminder))
}

#[tauri::command]
pub fn list_personal_reminders(app: AppHandle) -> Vec<PersonalReminderView> {
    let runtime = app.state::<crate::Runtime>();
    let file = crate::lock(&runtime.personal);
    views(&file)
}

#[tauri::command]
pub fn add_personal_reminder(
    input: PersonalReminderInput,
    app: AppHandle,
) -> Result<PersonalReminderView, FieldError> {
    let runtime = app.state::<crate::Runtime>();
    apply_add(&runtime, input)
}

#[tauri::command]
pub fn update_personal_reminder(
    id: String,
    input: PersonalReminderInput,
    app: AppHandle,
) -> Result<PersonalReminderView, FieldError> {
    let runtime = app.state::<crate::Runtime>();
    apply_update(&runtime, &id, input)
}

#[tauri::command]
pub fn set_personal_reminder_enabled(
    id: String,
    enabled: bool,
    app: AppHandle,
) -> Result<PersonalReminderView, FieldError> {
    let runtime = app.state::<crate::Runtime>();
    apply_enabled(&runtime, &id, enabled)
}

#[tauri::command]
pub fn remove_personal_reminder(
    id: String,
    app: AppHandle,
) -> Result<PersonalReminderView, FieldError> {
    let runtime = app.state::<crate::Runtime>();
    apply_remove(&runtime, &id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn offset() -> FixedOffset {
        FixedOffset::west_opt(5 * 3600).unwrap()
    }

    fn utc_from_local(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
        from_local(
            NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            hour,
            minute,
            offset(),
        )
        .unwrap()
    }

    fn reminder(kind: RepeatKind, date: Option<&str>, days: &[&str]) -> PersonalReminder {
        PersonalReminder {
            id: "r1".into(),
            text: "Call mom".into(),
            enabled: true,
            show_during_work: true,
            hour: 9,
            minute: 0,
            repeat: Repeat {
                kind,
                date: date.map(str::to_string),
                days: days.iter().map(|day| day.to_string()).collect(),
            },
        }
    }

    #[test]
    fn once_returns_that_date_when_it_is_still_ahead() {
        let reminder = reminder(RepeatKind::Once, Some("2026-12-21"), &[]);
        let after = utc_from_local(2026, 12, 20, 10, 0);
        let due = next_due_after(&reminder, after, offset()).unwrap();
        assert_eq!(due, utc_from_local(2026, 12, 21, 9, 0));
    }

    #[test]
    fn once_in_the_past_has_no_next_due() {
        let reminder = reminder(RepeatKind::Once, Some("2026-12-19"), &[]);
        let after = utc_from_local(2026, 12, 20, 10, 0);
        assert_eq!(next_due_after(&reminder, after, offset()), None);
    }

    #[test]
    fn daily_moves_to_the_next_morning_after_the_time_has_passed() {
        let reminder = reminder(RepeatKind::Daily, None, &[]);
        let after = utc_from_local(2026, 12, 20, 9, 0);
        let due = next_due_after(&reminder, after, offset()).unwrap();
        assert_eq!(due, utc_from_local(2026, 12, 21, 9, 0));
    }

    #[test]
    fn weekdays_skip_the_weekend() {
        let reminder = reminder(RepeatKind::Weekdays, None, &[]);
        let friday_after = utc_from_local(2026, 12, 18, 9, 0);
        let due = next_due_after(&reminder, friday_after, offset()).unwrap();
        assert_eq!(due, utc_from_local(2026, 12, 21, 9, 0));
        assert_eq!(to_local(due, offset()).weekday(), Weekday::Mon);
    }

    #[test]
    fn weekly_lands_on_the_chosen_days() {
        let reminder = reminder(RepeatKind::Weekly, None, &["mon", "wed"]);
        let after = utc_from_local(2026, 12, 21, 9, 0); // Monday
        let due = next_due_after(&reminder, after, offset()).unwrap();
        assert_eq!(due, utc_from_local(2026, 12, 23, 9, 0));
        assert_eq!(to_local(due, offset()).weekday(), Weekday::Wed);
    }

    #[test]
    fn a_nine_am_reminder_stays_at_nine_across_a_daylight_saving_shift() {
        let reminder = reminder(RepeatKind::Daily, None, &[]);
        let winter = FixedOffset::west_opt(5 * 3600).unwrap();
        let summer = FixedOffset::west_opt(4 * 3600).unwrap();
        let after_winter = winter
            .with_ymd_and_hms(2026, 3, 7, 10, 0, 0)
            .unwrap()
            .with_timezone(&Utc);
        let due_winter = next_due_after(&reminder, after_winter, winter).unwrap();
        assert_eq!(to_local(due_winter, winter).hour(), 9);

        let after_summer = summer
            .with_ymd_and_hms(2026, 3, 8, 10, 0, 0)
            .unwrap()
            .with_timezone(&Utc);
        let due_summer = next_due_after(&reminder, after_summer, summer).unwrap();
        assert_eq!(to_local(due_summer, summer).hour(), 9);
        assert_ne!(due_winter.hour(), due_summer.hour());
    }

    #[test]
    fn text_is_trimmed_and_capped_at_eighty_characters() {
        assert_eq!(validate_text("  Call mom  ").unwrap(), "Call mom");
        assert!(validate_text("").is_err());
        assert!(validate_text(&"a".repeat(80)).is_ok());
        let too_long = validate_text(&"a".repeat(81)).unwrap_err();
        assert_eq!(too_long.field, "text");
    }

    #[test]
    fn reminders_round_trip_through_the_file() {
        let dir = std::env::temp_dir().join(format!(
            "aside-personal-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let mut file = PersonalRemindersFile::default();
        add(
            &mut file,
            PersonalReminderInput {
                text: "Call mom".into(),
                hour: 18,
                minute: 0,
                repeat: Repeat {
                    kind: RepeatKind::Weekly,
                    date: None,
                    days: vec!["sun".into()],
                },
                show_during_work: true,
                enabled: true,
            },
        )
        .unwrap();
        save(&dir, &file).unwrap();
        let loaded = load(&dir);
        assert_eq!(loaded.reminders.len(), 1);
        assert_eq!(loaded.reminders[0].text, "Call mom");
        let _ = std::fs::remove_dir_all(dir);
    }
}
