use serde::{Deserialize, Serialize};

use crate::overlay::DisplayMode;

pub const SETTINGS_SCHEMA_VERSION: u32 = 6;
pub const ONBOARDING_VERSION: u32 = 1;
pub const DEFAULT_WORK_MINUTES: u32 = 25;
pub const DEFAULT_BREAK_MINUTES: u32 = 5;
pub const DEFAULT_SNOOZE_MINUTES: u32 = 60;
pub const DEFAULT_RANDOM_ENABLED: bool = true;
pub const DEFAULT_RANDOM_ACTIVE_START_MINUTES: u32 = 9 * 60;
pub const DEFAULT_RANDOM_ACTIVE_END_MINUTES: u32 = 18 * 60;
pub const DEFAULT_RANDOM_INTERVAL_MIN_MINUTES: u32 = 25;
pub const DEFAULT_RANDOM_INTERVAL_MAX_MINUTES: u32 = 55;
pub const DEFAULT_RANDOM_DAILY_CAP: u32 = 6;
pub const DEFAULT_RANDOM_COOLDOWN_MINUTES: u32 = 20;
pub const DEFAULT_WATER_ENABLED: bool = true;
pub const DEFAULT_WATER_MINUTES: u32 = 60;
pub const DEFAULT_BREAK_REMINDER_ENABLED: bool = true;
pub const DEFAULT_BREAK_ACTIVE_MINUTES: u32 = 50;
pub const DEFAULT_AWAY_MINUTES: u32 = 5;
pub const DEFAULT_START_HIDDEN: bool = true;
pub const MIN_INTERVAL_MINUTES: u32 = 1;
pub const MAX_INTERVAL_MINUTES: u32 = 180;
pub const MIN_SNOOZE_MINUTES: u32 = 5;
pub const MAX_SNOOZE_MINUTES: u32 = 480;
pub const MIN_DAY_MINUTE: u32 = 0;
pub const MAX_DAY_MINUTE: u32 = 24 * 60 - 1;
pub const MIN_DAILY_CAP: u32 = 1;
pub const MAX_DAILY_CAP: u32 = 24;
pub const MIN_COOLDOWN_MINUTES: u32 = 1;
pub const MAX_COOLDOWN_MINUTES: u32 = 480;
pub const MIN_AWAY_MINUTES: u32 = 1;
pub const MAX_AWAY_MINUTES: u32 = 180;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub schema_version: u32,
    pub work_minutes: u32,
    pub break_minutes: u32,
    pub snooze_minutes: u32,
    #[serde(default = "default_random_enabled")]
    pub random_enabled: bool,
    #[serde(default = "default_random_active_start")]
    pub random_active_start_minutes: u32,
    #[serde(default = "default_random_active_end")]
    pub random_active_end_minutes: u32,
    #[serde(default = "default_random_interval_min")]
    pub random_interval_min_minutes: u32,
    #[serde(default = "default_random_interval_max")]
    pub random_interval_max_minutes: u32,
    #[serde(default = "default_random_daily_cap")]
    pub random_daily_cap: u32,
    #[serde(default = "default_random_cooldown")]
    pub random_cooldown_minutes: u32,
    #[serde(default = "default_water_enabled")]
    pub water_enabled: bool,
    #[serde(default = "default_water_minutes")]
    pub water_minutes: u32,
    #[serde(default = "default_break_reminder_enabled")]
    pub break_enabled: bool,
    #[serde(default = "default_break_active_minutes")]
    pub break_active_minutes: u32,
    #[serde(default = "default_away_minutes")]
    pub away_minutes: u32,
    #[serde(default = "default_start_hidden")]
    pub start_hidden: bool,
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub display_key: Option<String>,
    #[serde(default)]
    pub onboarding_completed_at: Option<String>,
    #[serde(default)]
    pub onboarding_version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsInput {
    pub work_minutes: u32,
    pub break_minutes: u32,
    pub snooze_minutes: u32,
    #[serde(default = "default_random_enabled")]
    pub random_enabled: bool,
    #[serde(default = "default_random_active_start")]
    pub random_active_start_minutes: u32,
    #[serde(default = "default_random_active_end")]
    pub random_active_end_minutes: u32,
    #[serde(default = "default_random_interval_min")]
    pub random_interval_min_minutes: u32,
    #[serde(default = "default_random_interval_max")]
    pub random_interval_max_minutes: u32,
    #[serde(default = "default_random_daily_cap")]
    pub random_daily_cap: u32,
    #[serde(default = "default_random_cooldown")]
    pub random_cooldown_minutes: u32,
    #[serde(default = "default_water_enabled")]
    pub water_enabled: bool,
    #[serde(default = "default_water_minutes")]
    pub water_minutes: u32,
    #[serde(default = "default_break_reminder_enabled")]
    pub break_enabled: bool,
    #[serde(default = "default_break_active_minutes")]
    pub break_active_minutes: u32,
    #[serde(default = "default_away_minutes")]
    pub away_minutes: u32,
    #[serde(default = "default_start_hidden")]
    pub start_hidden: bool,
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub display_key: Option<String>,
}

fn default_random_enabled() -> bool {
    DEFAULT_RANDOM_ENABLED
}
fn default_random_active_start() -> u32 {
    DEFAULT_RANDOM_ACTIVE_START_MINUTES
}
fn default_random_active_end() -> u32 {
    DEFAULT_RANDOM_ACTIVE_END_MINUTES
}
fn default_random_interval_min() -> u32 {
    DEFAULT_RANDOM_INTERVAL_MIN_MINUTES
}
fn default_random_interval_max() -> u32 {
    DEFAULT_RANDOM_INTERVAL_MAX_MINUTES
}
fn default_random_daily_cap() -> u32 {
    DEFAULT_RANDOM_DAILY_CAP
}
fn default_random_cooldown() -> u32 {
    DEFAULT_RANDOM_COOLDOWN_MINUTES
}
fn default_water_enabled() -> bool {
    DEFAULT_WATER_ENABLED
}
fn default_water_minutes() -> u32 {
    DEFAULT_WATER_MINUTES
}
fn default_break_reminder_enabled() -> bool {
    DEFAULT_BREAK_REMINDER_ENABLED
}
fn default_break_active_minutes() -> u32 {
    DEFAULT_BREAK_ACTIVE_MINUTES
}
fn default_away_minutes() -> u32 {
    DEFAULT_AWAY_MINUTES
}
fn default_start_hidden() -> bool {
    DEFAULT_START_HIDDEN
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            work_minutes: DEFAULT_WORK_MINUTES,
            break_minutes: DEFAULT_BREAK_MINUTES,
            snooze_minutes: DEFAULT_SNOOZE_MINUTES,
            random_enabled: DEFAULT_RANDOM_ENABLED,
            random_active_start_minutes: DEFAULT_RANDOM_ACTIVE_START_MINUTES,
            random_active_end_minutes: DEFAULT_RANDOM_ACTIVE_END_MINUTES,
            random_interval_min_minutes: DEFAULT_RANDOM_INTERVAL_MIN_MINUTES,
            random_interval_max_minutes: DEFAULT_RANDOM_INTERVAL_MAX_MINUTES,
            random_daily_cap: DEFAULT_RANDOM_DAILY_CAP,
            random_cooldown_minutes: DEFAULT_RANDOM_COOLDOWN_MINUTES,
            water_enabled: DEFAULT_WATER_ENABLED,
            water_minutes: DEFAULT_WATER_MINUTES,
            break_enabled: DEFAULT_BREAK_REMINDER_ENABLED,
            break_active_minutes: DEFAULT_BREAK_ACTIVE_MINUTES,
            away_minutes: DEFAULT_AWAY_MINUTES,
            start_hidden: DEFAULT_START_HIDDEN,
            display_mode: DisplayMode::Primary,
            display_key: None,
            onboarding_completed_at: None,
            onboarding_version: 0,
        }
    }
}

impl Settings {
    pub fn is_onboarding_complete(&self) -> bool {
        self.onboarding_completed_at.is_some()
    }

    pub fn mark_onboarding_complete(&mut self, completed_at: String) {
        self.onboarding_completed_at = Some(completed_at);
        self.onboarding_version = ONBOARDING_VERSION;
    }

    pub fn apply_input(&self, input: SettingsInput) -> Result<Self, String> {
        let mut next = Self::from_input(input)?;
        next.onboarding_completed_at = self.onboarding_completed_at.clone();
        next.onboarding_version = self.onboarding_version;
        Ok(next)
    }

    pub fn with_field(&self, key: &str, value: &str) -> Result<Self, String> {
        let mut input = SettingsInput {
            work_minutes: self.work_minutes,
            break_minutes: self.break_minutes,
            snooze_minutes: self.snooze_minutes,
            random_enabled: self.random_enabled,
            random_active_start_minutes: self.random_active_start_minutes,
            random_active_end_minutes: self.random_active_end_minutes,
            random_interval_min_minutes: self.random_interval_min_minutes,
            random_interval_max_minutes: self.random_interval_max_minutes,
            random_daily_cap: self.random_daily_cap,
            random_cooldown_minutes: self.random_cooldown_minutes,
            water_enabled: self.water_enabled,
            water_minutes: self.water_minutes,
            break_enabled: self.break_enabled,
            break_active_minutes: self.break_active_minutes,
            away_minutes: self.away_minutes,
            start_hidden: self.start_hidden,
            display_mode: self.display_mode,
            display_key: self.display_key.clone(),
        };
        match key {
            "work-minutes" => input.work_minutes = parse_minutes(value, "Work")?,
            "break-minutes" => input.break_minutes = parse_minutes(value, "Break")?,
            "snooze-minutes" => input.snooze_minutes = parse_minutes(value, "Snooze")?,
            "random-enabled" => input.random_enabled = parse_bool(value, "random-enabled")?,
            "active-start" => {
                input.random_active_start_minutes = parse_minutes(value, "Active hours start")?
            }
            "active-end" => {
                input.random_active_end_minutes = parse_minutes(value, "Active hours end")?
            }
            "interval-min" => {
                input.random_interval_min_minutes = parse_minutes(value, "Interval minimum")?
            }
            "interval-max" => {
                input.random_interval_max_minutes = parse_minutes(value, "Interval maximum")?
            }
            "daily-cap" => input.random_daily_cap = parse_minutes(value, "Daily cap")?,
            "cooldown" => input.random_cooldown_minutes = parse_minutes(value, "Cooldown")?,
            "water-enabled" => input.water_enabled = parse_bool(value, "water-enabled")?,
            "water-minutes" => input.water_minutes = parse_minutes(value, "Water")?,
            "break-enabled" => input.break_enabled = parse_bool(value, "break-enabled")?,
            "break-active-minutes" => {
                input.break_active_minutes = parse_minutes(value, "Take-a-break")?
            }
            "away-minutes" => input.away_minutes = parse_minutes(value, "Away")?,
            "start-hidden" => input.start_hidden = parse_bool(value, "start-hidden")?,
            "display-mode" => input.display_mode = DisplayMode::parse(value)?,
            "display" => {
                let trimmed = value.trim();
                if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
                    input.display_key = None;
                    input.display_mode = DisplayMode::Primary;
                } else {
                    input.display_key = Some(trimmed.to_string());
                    input.display_mode = DisplayMode::Specific;
                }
            }
            _ => {
                return Err(
                    "Unknown setting. Use work-minutes, break-minutes, snooze-minutes, random-enabled, active-start, active-end, interval-min, interval-max, daily-cap, cooldown, water-enabled, water-minutes, break-enabled, break-active-minutes, away-minutes, start-hidden, display-mode, or display."
                        .into(),
                );
            }
        }
        self.apply_input(input)
    }

    pub fn from_input(input: SettingsInput) -> Result<Self, String> {
        let work_minutes = validate_interval(input.work_minutes, "Work")?;
        let break_minutes = validate_interval(input.break_minutes, "Break")?;
        let snooze_minutes = validate_snooze(input.snooze_minutes)?;
        let random_active_start_minutes =
            validate_day_minute(input.random_active_start_minutes, "Active hours start")?;
        let random_active_end_minutes =
            validate_day_minute(input.random_active_end_minutes, "Active hours end")?;
        if random_active_start_minutes >= random_active_end_minutes {
            return Err("Active hours start must be before end.".into());
        }
        let random_interval_min_minutes =
            validate_interval(input.random_interval_min_minutes, "Interval minimum")?;
        let random_interval_max_minutes =
            validate_interval(input.random_interval_max_minutes, "Interval maximum")?;
        if random_interval_min_minutes > random_interval_max_minutes {
            return Err("Interval minimum must be at most the maximum.".into());
        }
        let random_daily_cap = validate_cap(input.random_daily_cap)?;
        let random_cooldown_minutes = validate_cooldown(input.random_cooldown_minutes)?;
        let water_minutes = validate_interval(input.water_minutes, "Water")?;
        let break_active_minutes = validate_interval(input.break_active_minutes, "Take-a-break")?;
        let away_minutes = validate_away(input.away_minutes)?;
        let display_key = input
            .display_key
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        Ok(Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            work_minutes,
            break_minutes,
            snooze_minutes,
            random_enabled: input.random_enabled,
            random_active_start_minutes,
            random_active_end_minutes,
            random_interval_min_minutes,
            random_interval_max_minutes,
            random_daily_cap,
            random_cooldown_minutes,
            water_enabled: input.water_enabled,
            water_minutes,
            break_enabled: input.break_enabled,
            break_active_minutes,
            away_minutes,
            start_hidden: input.start_hidden,
            display_mode: input.display_mode,
            display_key,
            onboarding_completed_at: None,
            onboarding_version: 0,
        })
    }

    pub fn parse_or_default(value: Result<Self, crate::persist::PersistError>) -> Self {
        match value {
            Ok(settings) => settings.validated_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn validated_or_default(self) -> Self {
        if self.schema_version != 1
            && self.schema_version != 2
            && self.schema_version != 3
            && self.schema_version != 4
            && self.schema_version != 5
            && self.schema_version != SETTINGS_SCHEMA_VERSION
        {
            return Self::default();
        }

        let pre_onboarding_schema = self.schema_version < 5;
        let onboarding_completed_at = self.onboarding_completed_at.or_else(|| {
            if pre_onboarding_schema {
                Some(chrono::Utc::now().to_rfc3339())
            } else {
                None
            }
        });
        let onboarding_version = if onboarding_completed_at.is_some() {
            if self.onboarding_version == 0 {
                ONBOARDING_VERSION
            } else {
                self.onboarding_version
            }
        } else {
            0
        };

        let mut next = Self::from_input(SettingsInput {
            work_minutes: self.work_minutes,
            break_minutes: self.break_minutes,
            snooze_minutes: self.snooze_minutes,
            random_enabled: self.random_enabled,
            random_active_start_minutes: self.random_active_start_minutes,
            random_active_end_minutes: self.random_active_end_minutes,
            random_interval_min_minutes: self.random_interval_min_minutes,
            random_interval_max_minutes: self.random_interval_max_minutes,
            random_daily_cap: self.random_daily_cap,
            random_cooldown_minutes: self.random_cooldown_minutes,
            water_enabled: self.water_enabled,
            water_minutes: self.water_minutes,
            break_enabled: self.break_enabled,
            break_active_minutes: self.break_active_minutes,
            away_minutes: self.away_minutes,
            start_hidden: self.start_hidden,
            display_mode: self.display_mode,
            display_key: self.display_key,
        })
        .unwrap_or_default();
        next.onboarding_completed_at = onboarding_completed_at;
        next.onboarding_version = onboarding_version;
        next
    }

    pub fn duration_for(&self, phase: crate::pomodoro::IntervalPhase) -> u32 {
        match phase {
            crate::pomodoro::IntervalPhase::Work => self.work_minutes,
            crate::pomodoro::IntervalPhase::Break => self.break_minutes,
        }
    }

    pub fn reminder_settings(&self) -> crate::reminder::ReminderSettings {
        crate::reminder::ReminderSettings {
            water_enabled: self.water_enabled,
            water_minutes: self.water_minutes,
            break_enabled: self.break_enabled,
            break_active_minutes: self.break_active_minutes,
            away_minutes: self.away_minutes,
        }
    }
}

fn parse_minutes(value: &str, label: &str) -> Result<u32, String> {
    value
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("{label} must be a whole number."))
}

fn parse_bool(value: &str, key: &str) -> Result<bool, String> {
    match value.trim() {
        "true" | "on" | "1" => Ok(true),
        "false" | "off" | "0" => Ok(false),
        _ => Err(format!("{key} must be true or false.")),
    }
}

fn validate_interval(minutes: u32, label: &str) -> Result<u32, String> {
    if (MIN_INTERVAL_MINUTES..=MAX_INTERVAL_MINUTES).contains(&minutes) {
        Ok(minutes)
    } else {
        Err(format!(
            "{label} must be between {MIN_INTERVAL_MINUTES} and {MAX_INTERVAL_MINUTES} minutes."
        ))
    }
}

fn validate_snooze(minutes: u32) -> Result<u32, String> {
    if (MIN_SNOOZE_MINUTES..=MAX_SNOOZE_MINUTES).contains(&minutes) {
        Ok(minutes)
    } else {
        Err(format!(
            "Snooze appearances must be between {MIN_SNOOZE_MINUTES} and {MAX_SNOOZE_MINUTES} minutes."
        ))
    }
}

fn validate_day_minute(minutes: u32, label: &str) -> Result<u32, String> {
    if (MIN_DAY_MINUTE..=MAX_DAY_MINUTE).contains(&minutes) {
        Ok(minutes)
    } else {
        Err(format!("{label} must be a time on the same local day."))
    }
}

fn validate_cap(cap: u32) -> Result<u32, String> {
    if (MIN_DAILY_CAP..=MAX_DAILY_CAP).contains(&cap) {
        Ok(cap)
    } else {
        Err(format!(
            "Daily cap must be between {MIN_DAILY_CAP} and {MAX_DAILY_CAP}."
        ))
    }
}

fn validate_cooldown(minutes: u32) -> Result<u32, String> {
    if (MIN_COOLDOWN_MINUTES..=MAX_COOLDOWN_MINUTES).contains(&minutes) {
        Ok(minutes)
    } else {
        Err(format!(
            "Send away cooldown must be between {MIN_COOLDOWN_MINUTES} and {MAX_COOLDOWN_MINUTES} minutes."
        ))
    }
}

fn validate_away(minutes: u32) -> Result<u32, String> {
    if (MIN_AWAY_MINUTES..=MAX_AWAY_MINUTES).contains(&minutes) {
        Ok(minutes)
    } else {
        Err(format!(
            "Away must be between {MIN_AWAY_MINUTES} and {MAX_AWAY_MINUTES} minutes."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical_input() -> SettingsInput {
        SettingsInput {
            work_minutes: 25,
            break_minutes: 5,
            snooze_minutes: 60,
            random_enabled: true,
            random_active_start_minutes: 9 * 60,
            random_active_end_minutes: 18 * 60,
            random_interval_min_minutes: 25,
            random_interval_max_minutes: 55,
            random_daily_cap: 6,
            random_cooldown_minutes: 20,
            water_enabled: true,
            water_minutes: 60,
            break_enabled: true,
            break_active_minutes: 50,
            away_minutes: 5,
            start_hidden: true,
            display_mode: DisplayMode::Primary,
            display_key: None,
        }
    }

    #[test]
    fn defaults_are_the_canonical_v0_durations() {
        let settings = Settings::default();
        assert_eq!(settings.work_minutes, 25);
        assert_eq!(settings.break_minutes, 5);
        assert_eq!(settings.snooze_minutes, 60);
        assert!(settings.random_enabled);
        assert_eq!(settings.random_daily_cap, 6);
        assert_eq!(settings.random_cooldown_minutes, 20);
        assert!(settings.water_enabled);
        assert_eq!(settings.water_minutes, 60);
        assert!(settings.break_enabled);
        assert_eq!(settings.break_active_minutes, 50);
        assert_eq!(settings.away_minutes, 5);
        assert!(settings.start_hidden);
        assert_eq!(settings.display_mode, DisplayMode::Primary);
        assert_eq!(settings.display_key, None);
        assert_eq!(settings.onboarding_completed_at, None);
        assert_eq!(settings.onboarding_version, 0);
        assert!(!settings.is_onboarding_complete());
    }

    #[test]
    fn v3_file_keeps_settings_and_defaults_start_hidden_true() {
        let parsed: Settings = serde_json::from_str(
            r#"{"schemaVersion":3,"workMinutes":40,"breakMinutes":10,"snoozeMinutes":15,"randomEnabled":false,"randomActiveStartMinutes":540,"randomActiveEndMinutes":1080,"randomIntervalMinMinutes":25,"randomIntervalMaxMinutes":55,"randomDailyCap":6,"randomCooldownMinutes":20,"waterEnabled":true,"waterMinutes":45,"breakEnabled":true,"breakActiveMinutes":50,"awayMinutes":5}"#,
        )
        .unwrap();
        let settings = parsed.validated_or_default();
        assert_eq!(settings.work_minutes, 40);
        assert_eq!(settings.water_minutes, 45);
        assert!(settings.start_hidden);
        assert!(settings.is_onboarding_complete());
        assert_eq!(settings.onboarding_version, ONBOARDING_VERSION);
        assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
    }

    #[test]
    fn v4_file_migrates_as_onboarding_complete() {
        let parsed: Settings = serde_json::from_str(
            r#"{"schemaVersion":4,"workMinutes":30,"breakMinutes":5,"snoozeMinutes":60,"randomEnabled":true,"randomActiveStartMinutes":540,"randomActiveEndMinutes":1080,"randomIntervalMinMinutes":25,"randomIntervalMaxMinutes":55,"randomDailyCap":6,"randomCooldownMinutes":20,"waterEnabled":true,"waterMinutes":60,"breakEnabled":true,"breakActiveMinutes":50,"awayMinutes":5,"startHidden":false}"#,
        )
        .unwrap();
        let settings = parsed.validated_or_default();
        assert_eq!(settings.work_minutes, 30);
        assert!(!settings.start_hidden);
        assert!(settings.is_onboarding_complete());
        assert_eq!(settings.onboarding_version, ONBOARDING_VERSION);
        assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
    }

    #[test]
    fn v5_file_preserves_incomplete_and_complete_onboarding_state() {
        let incomplete: Settings = serde_json::from_str(
            r#"{"schemaVersion":5,"workMinutes":25,"breakMinutes":5,"snoozeMinutes":60,"onboardingCompletedAt":null,"onboardingVersion":0}"#,
        )
        .unwrap();
        let incomplete = incomplete.validated_or_default();
        assert!(!incomplete.is_onboarding_complete());
        assert_eq!(incomplete.onboarding_version, 0);
        assert_eq!(incomplete.display_mode, DisplayMode::Primary);
        assert_eq!(incomplete.display_key, None);
        assert_eq!(incomplete.schema_version, SETTINGS_SCHEMA_VERSION);

        let complete: Settings = serde_json::from_str(
            r#"{"schemaVersion":5,"workMinutes":25,"breakMinutes":5,"snoozeMinutes":60,"onboardingCompletedAt":"2026-12-28T10:00:00Z","onboardingVersion":1}"#,
        )
        .unwrap();
        let complete = complete.validated_or_default();
        assert!(complete.is_onboarding_complete());
        assert_eq!(
            complete.onboarding_completed_at.as_deref(),
            Some("2026-12-28T10:00:00Z")
        );
        assert_eq!(complete.onboarding_version, 1);

        let updated = complete.with_field("work-minutes", "45").unwrap();
        assert_eq!(updated.work_minutes, 45);
        assert_eq!(
            updated.onboarding_completed_at.as_deref(),
            Some("2026-12-28T10:00:00Z")
        );
        assert_eq!(updated.onboarding_version, 1);
    }

    #[test]
    fn rejects_out_of_range_durations() {
        let mut input = canonical_input();
        input.work_minutes = 0;
        assert!(Settings::from_input(input).is_err());
    }

    #[test]
    fn rejects_inverted_active_hours() {
        let mut input = canonical_input();
        input.random_active_start_minutes = 18 * 60;
        input.random_active_end_minutes = 9 * 60;
        assert!(Settings::from_input(input).is_err());
    }

    #[test]
    fn unknown_schema_falls_back_to_defaults() {
        let mut settings = Settings::default();
        settings.schema_version = 99;
        settings.work_minutes = 40;
        assert_eq!(settings.validated_or_default(), Settings::default());
    }

    #[test]
    fn v1_file_keeps_pomodoro_durations_and_fills_random_defaults() {
        let parsed: Settings = serde_json::from_str(
            r#"{"schemaVersion":1,"workMinutes":40,"breakMinutes":10,"snoozeMinutes":15}"#,
        )
        .unwrap();
        let settings = parsed.validated_or_default();
        assert_eq!(settings.work_minutes, 40);
        assert_eq!(settings.break_minutes, 10);
        assert_eq!(settings.snooze_minutes, 15);
        assert!(settings.random_enabled);
        assert_eq!(settings.random_interval_min_minutes, 25);
        assert!(settings.water_enabled);
        assert_eq!(settings.water_minutes, 60);
        assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
    }

    #[test]
    fn v2_file_keeps_random_settings_and_fills_reminder_defaults() {
        let parsed: Settings = serde_json::from_str(
            r#"{"schemaVersion":2,"workMinutes":40,"breakMinutes":10,"snoozeMinutes":15,"randomEnabled":false,"randomActiveStartMinutes":540,"randomActiveEndMinutes":1080,"randomIntervalMinMinutes":25,"randomIntervalMaxMinutes":55,"randomDailyCap":6,"randomCooldownMinutes":20}"#,
        )
        .unwrap();
        let settings = parsed.validated_or_default();
        assert_eq!(settings.work_minutes, 40);
        assert!(!settings.random_enabled);
        assert!(settings.water_enabled);
        assert_eq!(settings.break_active_minutes, 50);
        assert_eq!(settings.away_minutes, 5);
        assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
    }

    #[test]
    fn one_field_keeps_the_rest() {
        let settings = Settings::default()
            .with_field("work-minutes", "50")
            .unwrap();
        assert_eq!(settings.work_minutes, 50);
        assert_eq!(settings.break_minutes, 5);
        assert!(Settings::default()
            .with_field("random-enabled", "no")
            .is_err());
        assert!(
            !Settings::default()
                .with_field("random-enabled", "false")
                .unwrap()
                .random_enabled
        );
        assert_eq!(
            Settings::default()
                .with_field("water-minutes", "1")
                .unwrap()
                .water_minutes,
            1
        );
        assert_eq!(
            Settings::default()
                .with_field("away-minutes", "1")
                .unwrap()
                .away_minutes,
            1
        );
        let pinned = Settings::default()
            .with_field("display", "\\\\.\\DISPLAY2|-1920,0|1920x1080|150")
            .unwrap();
        assert_eq!(pinned.display_mode, DisplayMode::Specific);
        assert_eq!(
            pinned.display_key.as_deref(),
            Some("\\\\.\\DISPLAY2|-1920,0|1920x1080|150")
        );
        let cursor = pinned.with_field("display-mode", "cursor").unwrap();
        assert_eq!(cursor.display_mode, DisplayMode::Cursor);
        assert_eq!(
            cursor.display_key.as_deref(),
            Some("\\\\.\\DISPLAY2|-1920,0|1920x1080|150")
        );
    }
}
