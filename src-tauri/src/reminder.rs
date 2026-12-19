//! Water and take-a-break Reminders.
//!
//! Pure state and rules. `now` and the time since last input are passed in,
//! so tests never call the OS or Tauri.

use std::time::Duration;

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::{Deserialize, Serialize};

use crate::visits::VisitOutcome;

pub const REMINDER_STATE_SCHEMA_VERSION: u32 = 1;
pub const TRIGGER_WATER: &str = "reminder.water";
pub const TRIGGER_TAKE_BREAK: &str = "reminder.take_break";

pub const DEFAULT_WATER_ENABLED: bool = true;
pub const DEFAULT_WATER_MINUTES: u32 = 60;
pub const DEFAULT_BREAK_ENABLED: bool = true;
pub const DEFAULT_BREAK_ACTIVE_MINUTES: u32 = 50;
pub const DEFAULT_AWAY_MINUTES: u32 = 5;
/// Longest gap between ticks that still counts as observed active time.
/// A quit, relaunch, or sleep leaves a larger gap, and that time is not counted.
pub const MAX_OBSERVED_TICK_MS: u64 = 5_000;
/// Persist take-a-break's active count at most this often, unless another field changed.
pub const TAKE_BREAK_PERSIST_MS: u64 = 15_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedVisit {
    pub trigger: &'static str,
    pub outcome: VisitOutcome,
    pub reason: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderState {
    pub schema_version: u32,
    pub water_next_due_utc_ms: Option<i64>,
    pub take_break_active_ms: u64,
    pub water_held: bool,
    pub take_break_held: bool,
    pub last_tick_utc_ms: Option<i64>,
    pub held_awaiting_surface: bool,
}

impl Default for ReminderState {
    fn default() -> Self {
        Self {
            schema_version: REMINDER_STATE_SCHEMA_VERSION,
            water_next_due_utc_ms: None,
            take_break_active_ms: 0,
            water_held: false,
            take_break_held: false,
            last_tick_utc_ms: None,
            held_awaiting_surface: false,
        }
    }
}

impl ReminderState {
    pub fn validated_or_default(self) -> Self {
        if self.schema_version != REMINDER_STATE_SCHEMA_VERSION {
            return Self::default();
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReminderSettings {
    pub water_enabled: bool,
    pub water_minutes: u32,
    pub break_enabled: bool,
    pub break_active_minutes: u32,
    pub away_minutes: u32,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        Self {
            water_enabled: DEFAULT_WATER_ENABLED,
            water_minutes: DEFAULT_WATER_MINUTES,
            break_enabled: DEFAULT_BREAK_ENABLED,
            break_active_minutes: DEFAULT_BREAK_ACTIVE_MINUTES,
            away_minutes: DEFAULT_AWAY_MINUTES,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TickInput {
    pub now: DateTime<Utc>,
    pub since_last_input: Option<Duration>,
    pub work_running: bool,
    pub break_completed: bool,
    pub snoozed: bool,
    pub visit_on_stage: bool,
    pub pomodoro_waiting: bool,
    pub settings: ReminderSettings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReminderTick {
    None,
    PrepareHeld,
    Play { trigger: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickResult {
    pub action: ReminderTick,
    pub records: Vec<RecordedVisit>,
}

#[derive(Debug)]
pub struct ReminderSchedule {
    state: ReminderState,
}

impl Default for ReminderSchedule {
    fn default() -> Self {
        Self::new()
    }
}

impl ReminderSchedule {
    pub fn new() -> Self {
        Self::from_saved(ReminderState::default())
    }

    pub fn from_saved(state: ReminderState) -> Self {
        Self {
            state: state.validated_or_default(),
        }
    }

    pub fn state(&self) -> &ReminderState {
        &self.state
    }

    pub fn wants_surface_lead(
        &self,
        settings: &ReminderSettings,
        now: DateTime<Utc>,
        lead: ChronoDuration,
        snoozed: bool,
        away: bool,
        work_running: bool,
    ) -> bool {
        if snoozed {
            return false;
        }
        if self.state.held_awaiting_surface
            || ((self.state.water_held || self.state.take_break_held) && !away)
        {
            return true;
        }
        let lead_ms = lead.num_milliseconds();
        if settings.water_enabled && !self.state.water_held {
            if let Some(due_ms) = self.state.water_next_due_utc_ms {
                let remaining_ms = due_ms - now.timestamp_millis();
                if remaining_ms > 0 && remaining_ms <= lead_ms {
                    return true;
                }
            }
        }
        if !settings.break_enabled || work_running || away {
            return false;
        }
        let threshold = u64::from(settings.break_active_minutes.max(1)) * 60_000;
        let remaining_ms = threshold.saturating_sub(self.state.take_break_active_ms);
        remaining_ms > 0 && remaining_ms <= lead_ms as u64
    }

    pub fn tick(&mut self, input: TickInput) -> TickResult {
        let mut records = Vec::new();
        let now_ms = input.now.timestamp_millis();
        let elapsed_ms = self
            .state
            .last_tick_utc_ms
            .map(|last| now_ms.saturating_sub(last).max(0) as u64)
            .unwrap_or(0)
            .min(MAX_OBSERVED_TICK_MS);
        self.state.last_tick_utc_ms = Some(now_ms);

        let away = is_away(input.since_last_input, input.settings.away_minutes);
        self.ensure_water_clock(input.settings, input.now);

        if !input.settings.water_enabled {
            self.state.water_held = false;
        }
        if !input.settings.break_enabled {
            self.state.take_break_held = false;
            self.state.take_break_active_ms = 0;
        }

        self.advance_take_break(input, away, elapsed_ms, &mut records);
        if input.break_completed {
            self.reset_take_break();
        }
        self.advance_water(input, away, &mut records);

        if input.snoozed {
            self.drop_due_for_snooze(input, &mut records);
            self.state.held_awaiting_surface = false;
            return TickResult {
                action: ReminderTick::None,
                records,
            };
        }

        if away {
            self.state.held_awaiting_surface = false;
            return TickResult {
                action: ReminderTick::None,
                records,
            };
        }

        if input.visit_on_stage || input.pomodoro_waiting {
            return TickResult {
                action: ReminderTick::None,
                records,
            };
        }

        let held = self.state.water_held || self.state.take_break_held;
        if held && !self.state.held_awaiting_surface {
            self.state.held_awaiting_surface = true;
            return TickResult {
                action: ReminderTick::PrepareHeld,
                records,
            };
        }

        let water_ready = self.water_ready(input);
        let break_ready = self.take_break_ready(input);
        if water_ready && break_ready {
            records.push(RecordedVisit {
                trigger: TRIGGER_WATER,
                outcome: VisitOutcome::Replaced,
                reason: "Take-a-break came due with it.",
            });
            self.restart_water(input.settings, input.now);
            self.state.water_held = false;
            self.state.take_break_held = false;
            self.state.held_awaiting_surface = false;
            self.reset_take_break();
            return TickResult {
                action: ReminderTick::Play {
                    trigger: TRIGGER_TAKE_BREAK,
                },
                records,
            };
        }
        if break_ready {
            self.state.take_break_held = false;
            self.state.held_awaiting_surface = false;
            self.reset_take_break();
            return TickResult {
                action: ReminderTick::Play {
                    trigger: TRIGGER_TAKE_BREAK,
                },
                records,
            };
        }
        if water_ready {
            self.state.water_held = false;
            self.state.held_awaiting_surface = false;
            self.restart_water(input.settings, input.now);
            return TickResult {
                action: ReminderTick::Play {
                    trigger: TRIGGER_WATER,
                },
                records,
            };
        }

        self.state.held_awaiting_surface = false;
        TickResult {
            action: ReminderTick::None,
            records,
        }
    }

    fn ensure_water_clock(&mut self, settings: ReminderSettings, now: DateTime<Utc>) {
        if !settings.water_enabled {
            self.state.water_next_due_utc_ms = None;
            return;
        }
        if self.state.water_next_due_utc_ms.is_none() {
            self.restart_water(settings, now);
            return;
        }
        let latest = now + ChronoDuration::minutes(i64::from(settings.water_minutes.max(1)));
        if self
            .state
            .water_next_due_utc_ms
            .is_some_and(|due| due > latest.timestamp_millis())
        {
            self.state.water_next_due_utc_ms = Some(latest.timestamp_millis());
        }
    }

    fn restart_water(&mut self, settings: ReminderSettings, now: DateTime<Utc>) {
        let due = now + ChronoDuration::minutes(i64::from(settings.water_minutes.max(1)));
        self.state.water_next_due_utc_ms = Some(due.timestamp_millis());
    }

    fn reset_take_break(&mut self) {
        self.state.take_break_active_ms = 0;
        self.state.take_break_held = false;
    }

    fn advance_take_break(
        &mut self,
        input: TickInput,
        away: bool,
        elapsed_ms: u64,
        records: &mut Vec<RecordedVisit>,
    ) {
        if !input.settings.break_enabled {
            return;
        }
        if away {
            self.reset_take_break();
            return;
        }
        if input.work_running {
            if self.take_break_due(input.settings) || self.state.take_break_held {
                records.push(RecordedVisit {
                    trigger: TRIGGER_TAKE_BREAK,
                    outcome: VisitOutcome::Silenced,
                    reason: "Pomodoro Work is running.",
                });
                self.reset_take_break();
            }
            return;
        }
        self.state.take_break_active_ms = self.state.take_break_active_ms.saturating_add(elapsed_ms);
    }

    fn advance_water(&mut self, input: TickInput, away: bool, records: &mut Vec<RecordedVisit>) {
        if !input.settings.water_enabled {
            return;
        }
        let Some(due_ms) = self.state.water_next_due_utc_ms else {
            return;
        };
        if input.now.timestamp_millis() < due_ms {
            return;
        }
        if self.state.water_held {
            records.push(RecordedVisit {
                trigger: TRIGGER_WATER,
                outcome: VisitOutcome::Merged,
                reason: "A held water visit was already waiting.",
            });
            self.restart_water(input.settings, input.now);
            return;
        }
        if away {
            self.state.water_held = true;
            self.restart_water(input.settings, input.now);
        }
    }

    fn drop_due_for_snooze(&mut self, input: TickInput, records: &mut Vec<RecordedVisit>) {
        if input.settings.water_enabled
            && (self.water_due(input.now) || self.state.water_held)
        {
            records.push(RecordedVisit {
                trigger: TRIGGER_WATER,
                outcome: VisitOutcome::Dropped,
                reason: "Snooze was on.",
            });
            self.state.water_held = false;
            self.restart_water(input.settings, input.now);
        }
        if input.settings.break_enabled
            && (self.take_break_due(input.settings) || self.state.take_break_held)
        {
            records.push(RecordedVisit {
                trigger: TRIGGER_TAKE_BREAK,
                outcome: VisitOutcome::Dropped,
                reason: "Snooze was on.",
            });
            self.reset_take_break();
        }
    }

    fn water_due(&self, now: DateTime<Utc>) -> bool {
        self.state
            .water_next_due_utc_ms
            .is_some_and(|due| now.timestamp_millis() >= due)
    }

    fn take_break_due(&self, settings: ReminderSettings) -> bool {
        let threshold = u64::from(settings.break_active_minutes.max(1)) * 60_000;
        self.state.take_break_active_ms >= threshold
    }

    fn water_ready(&self, input: TickInput) -> bool {
        input.settings.water_enabled && (self.state.water_held || self.water_due(input.now))
    }

    fn take_break_ready(&self, input: TickInput) -> bool {
        input.settings.break_enabled
            && !input.work_running
            && (self.state.take_break_held || self.take_break_due(input.settings))
    }
}

pub fn reminder_needs_persist(saved: &ReminderState, current: &ReminderState) -> bool {
    saved.schema_version != current.schema_version
        || saved.water_next_due_utc_ms != current.water_next_due_utc_ms
        || saved.water_held != current.water_held
        || saved.take_break_held != current.take_break_held
        || saved.held_awaiting_surface != current.held_awaiting_surface
        || (saved.take_break_active_ms == 0 && current.take_break_active_ms != 0)
        || (current.take_break_active_ms == 0 && saved.take_break_active_ms != 0)
        || current
            .take_break_active_ms
            .abs_diff(saved.take_break_active_ms)
            >= TAKE_BREAK_PERSIST_MS
}

pub fn is_away(since_last_input: Option<Duration>, away_minutes: u32) -> bool {
    match since_last_input {
        Some(elapsed) => elapsed >= Duration::from_secs(u64::from(away_minutes.max(1)) * 60),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn utc(hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 19, hour, minute, second)
            .unwrap()
    }

    fn settings() -> ReminderSettings {
        ReminderSettings {
            water_enabled: true,
            water_minutes: 60,
            break_enabled: true,
            break_active_minutes: 50,
            away_minutes: 5,
        }
    }

    fn input(now: DateTime<Utc>) -> TickInput {
        TickInput {
            now,
            since_last_input: Some(Duration::from_secs(1)),
            work_running: false,
            break_completed: false,
            snoozed: false,
            visit_on_stage: false,
            pomodoro_waiting: false,
            settings: settings(),
        }
    }

    fn tick_active_seconds(
        schedule: &mut ReminderSchedule,
        start: DateTime<Utc>,
        seconds: i64,
        custom: ReminderSettings,
        visit_on_stage: bool,
    ) -> TickResult {
        let mut result = TickResult {
            action: ReminderTick::None,
            records: Vec::new(),
        };
        for second in 0..=seconds {
            let now = start + ChronoDuration::seconds(second);
            result = schedule.tick(TickInput {
                now,
                settings: custom,
                visit_on_stage,
                ..input(now)
            });
            if matches!(result.action, ReminderTick::Play { .. }) {
                return result;
            }
        }
        result
    }

    fn play_after_prepare(schedule: &mut ReminderSchedule, tick: TickInput) -> TickResult {
        let first = schedule.tick(tick);
        if first.action == ReminderTick::PrepareHeld {
            schedule.tick(TickInput {
                now: tick.now + ChronoDuration::seconds(1),
                ..tick
            })
        } else {
            first
        }
    }

    #[test]
    fn away_when_input_time_reaches_the_away_minutes() {
        assert!(!is_away(Some(Duration::from_secs(4 * 60 + 59)), 5));
        assert!(is_away(Some(Duration::from_secs(5 * 60)), 5));
        assert!(!is_away(None, 5));
    }

    #[test]
    fn first_tick_schedules_water_without_presenting() {
        let mut schedule = ReminderSchedule::new();
        let now = utc(10, 0, 0);
        let result = schedule.tick(input(now));
        assert_eq!(result.action, ReminderTick::None);
        assert!(schedule.state().water_next_due_utc_ms.unwrap() > now.timestamp_millis());
    }

    #[test]
    fn water_comes_due_every_n_minutes() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.break_enabled = false;
        let now = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(now)
        });
        let due = now + ChronoDuration::minutes(60);
        let result = schedule.tick(TickInput {
            settings: custom,
            ..input(due)
        });
        assert_eq!(
            result.action,
            ReminderTick::Play {
                trigger: TRIGGER_WATER
            }
        );
        assert!(schedule.state().water_next_due_utc_ms.unwrap() > due.timestamp_millis());
    }

    #[test]
    fn water_due_while_away_is_held_and_later_dues_merge() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.away_minutes = 1;
        let now = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(now)
        });
        let due = now + ChronoDuration::minutes(1);
        let away = TickInput {
            now: due,
            since_last_input: Some(Duration::from_secs(60)),
            settings: custom,
            ..input(due)
        };
        let held = schedule.tick(away);
        assert_eq!(held.action, ReminderTick::None);
        assert!(schedule.state().water_held);

        let later = due + ChronoDuration::minutes(1);
        let merged = schedule.tick(TickInput {
            now: later,
            since_last_input: Some(Duration::from_secs(120)),
            settings: custom,
            ..input(later)
        });
        assert_eq!(merged.action, ReminderTick::None);
        assert!(merged.records.iter().any(|record| {
            record.trigger == TRIGGER_WATER && record.outcome == VisitOutcome::Merged
        }));
        assert!(schedule.state().water_held);
    }

    #[test]
    fn held_water_plays_on_return_and_restarts_the_clock() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.away_minutes = 1;
        let now = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(now)
        });
        let due = now + ChronoDuration::minutes(1);
        schedule.tick(TickInput {
            now: due,
            since_last_input: Some(Duration::from_secs(60)),
            settings: custom,
            ..input(due)
        });
        let back = due + ChronoDuration::seconds(5);
        let prepared = schedule.tick(TickInput {
            now: back,
            settings: custom,
            ..input(back)
        });
        assert_eq!(prepared.action, ReminderTick::PrepareHeld);
        let played = schedule.tick(TickInput {
            now: back + ChronoDuration::seconds(1),
            settings: custom,
            ..input(back + ChronoDuration::seconds(1))
        });
        assert_eq!(
            played.action,
            ReminderTick::Play {
                trigger: TRIGGER_WATER
            }
        );
        assert!(!schedule.state().water_held);
        assert!(
            schedule.state().water_next_due_utc_ms.unwrap()
                > (back + ChronoDuration::seconds(1)).timestamp_millis()
        );
    }

    #[test]
    fn take_break_counts_active_minutes_and_an_away_gap_resets_it() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 2;
        custom.away_minutes = 1;
        let start = utc(10, 0, 0);
        tick_active_seconds(&mut schedule, start, 60, custom, false);
        assert!(schedule.state().take_break_active_ms >= 60_000);

        let away_at = start + ChronoDuration::minutes(2);
        schedule.tick(TickInput {
            now: away_at,
            since_last_input: Some(Duration::from_secs(60)),
            settings: custom,
            ..input(away_at)
        });
        assert_eq!(schedule.state().take_break_active_ms, 0);

        let back = away_at + ChronoDuration::seconds(5);
        let result = tick_active_seconds(&mut schedule, back, 120, custom, false);
        assert_eq!(
            result.action,
            ReminderTick::Play {
                trigger: TRIGGER_TAKE_BREAK
            }
        );
    }

    #[test]
    fn take_break_is_silenced_during_pomodoro_work_and_the_count_does_not_grow() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 1;
        let start = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            work_running: true,
            ..input(start)
        });
        let later = start + ChronoDuration::minutes(2);
        let result = schedule.tick(TickInput {
            now: later,
            settings: custom,
            work_running: true,
            ..input(later)
        });
        assert_eq!(result.action, ReminderTick::None);
        assert_eq!(schedule.state().take_break_active_ms, 0);
        assert!(!result
            .records
            .iter()
            .any(|record| record.outcome == VisitOutcome::Silenced));
    }

    #[test]
    fn take_break_already_due_is_silenced_when_work_starts() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 1;
        let start = utc(10, 0, 0);
        tick_active_seconds(&mut schedule, start, 60, custom, true);
        let due = start + ChronoDuration::seconds(60);
        let silenced = schedule.tick(TickInput {
            now: due + ChronoDuration::seconds(1),
            settings: custom,
            work_running: true,
            visit_on_stage: true,
            ..input(due)
        });
        assert!(silenced.records.iter().any(|record| {
            record.trigger == TRIGGER_TAKE_BREAK && record.outcome == VisitOutcome::Silenced
        }));
        assert_eq!(schedule.state().take_break_active_ms, 0);
    }

    #[test]
    fn a_completed_pomodoro_break_resets_take_a_break() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 2;
        let start = utc(10, 0, 0);
        tick_active_seconds(&mut schedule, start, 60, custom, false);
        assert!(schedule.state().take_break_active_ms > 0);
        schedule.tick(TickInput {
            now: start + ChronoDuration::minutes(1) + ChronoDuration::seconds(1),
            settings: custom,
            break_completed: true,
            ..input(start)
        });
        assert_eq!(schedule.state().take_break_active_ms, 0);
    }

    #[test]
    fn snooze_drops_a_due_reminder_and_restarts_its_clock() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.break_enabled = false;
        let start = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(start)
        });
        let due = start + ChronoDuration::minutes(1);
        let result = schedule.tick(TickInput {
            now: due,
            settings: custom,
            snoozed: true,
            ..input(due)
        });
        assert_eq!(result.action, ReminderTick::None);
        assert!(result.records.iter().any(|record| {
            record.trigger == TRIGGER_WATER && record.outcome == VisitOutcome::Dropped
        }));
        assert!(!schedule.state().water_held);
        let after = schedule.tick(TickInput {
            now: due + ChronoDuration::seconds(1),
            settings: custom,
            ..input(due)
        });
        assert_eq!(after.action, ReminderTick::None);
    }

    #[test]
    fn both_due_together_take_a_break_plays_and_water_is_replaced() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.break_active_minutes = 1;
        let start = utc(10, 0, 0);
        tick_active_seconds(&mut schedule, start, 59, custom, false);
        let due = start + ChronoDuration::seconds(60);
        let result = play_after_prepare(
            &mut schedule,
            TickInput {
                now: due,
                settings: custom,
                ..input(due)
            },
        );
        assert_eq!(
            result.action,
            ReminderTick::Play {
                trigger: TRIGGER_TAKE_BREAK
            }
        );
        assert!(result.records.iter().any(|record| {
            record.trigger == TRIGGER_WATER && record.outcome == VisitOutcome::Replaced
        }));
        assert!(schedule.state().water_next_due_utc_ms.unwrap() > due.timestamp_millis());
        assert_eq!(schedule.state().take_break_active_ms, 0);
    }

    #[test]
    fn a_visit_on_the_stage_makes_the_reminder_wait() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.break_enabled = false;
        let start = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(start)
        });
        let due = start + ChronoDuration::minutes(1);
        let waiting = schedule.tick(TickInput {
            now: due,
            settings: custom,
            visit_on_stage: true,
            ..input(due)
        });
        assert_eq!(waiting.action, ReminderTick::None);
        let played = schedule.tick(TickInput {
            now: due + ChronoDuration::seconds(1),
            settings: custom,
            ..input(due)
        });
        assert_eq!(
            played.action,
            ReminderTick::Play {
                trigger: TRIGGER_WATER
            }
        );
    }

    #[test]
    fn a_waiting_pomodoro_completion_goes_first() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.break_enabled = false;
        let start = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(start)
        });
        let due = start + ChronoDuration::minutes(1);
        let waiting = schedule.tick(TickInput {
            now: due,
            settings: custom,
            pomodoro_waiting: true,
            ..input(due)
        });
        assert_eq!(waiting.action, ReminderTick::None);
        let played = schedule.tick(TickInput {
            now: due + ChronoDuration::seconds(1),
            settings: custom,
            ..input(due)
        });
        assert_eq!(
            played.action,
            ReminderTick::Play {
                trigger: TRIGGER_WATER
            }
        );
    }

    #[test]
    fn unknown_input_time_never_counts_as_away_and_take_a_break_runs_on_the_clock() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 1;
        let start = utc(10, 0, 0);
        let mut result = TickResult {
            action: ReminderTick::None,
            records: Vec::new(),
        };
        for second in 0..=60 {
            let now = start + ChronoDuration::seconds(second);
            result = schedule.tick(TickInput {
                now,
                settings: custom,
                since_last_input: None,
                ..input(now)
            });
        }
        assert_eq!(
            result.action,
            ReminderTick::Play {
                trigger: TRIGGER_TAKE_BREAK
            }
        );
    }

    #[test]
    fn a_gap_the_app_was_not_observing_does_not_count_as_active_time() {
        let start = utc(10, 0, 0);
        let mut saved = ReminderState::default();
        saved.last_tick_utc_ms = Some(start.timestamp_millis());
        saved.take_break_active_ms = 10_000;
        let mut schedule = ReminderSchedule::from_saved(saved);
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 1;
        let later = start + ChronoDuration::minutes(50);
        let result = schedule.tick(TickInput {
            now: later,
            settings: custom,
            ..input(later)
        });
        assert_eq!(result.action, ReminderTick::None);
        assert!(schedule.state().take_break_active_ms < 60_000);
    }

    #[test]
    fn away_clears_a_take_a_break_that_was_already_due() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 1;
        custom.away_minutes = 1;
        let start = utc(10, 0, 0);
        tick_active_seconds(&mut schedule, start, 60, custom, true);
        assert!(schedule.state().take_break_active_ms >= 60_000);

        let due = start + ChronoDuration::seconds(60);
        let away_at = due + ChronoDuration::minutes(1);
        schedule.tick(TickInput {
            now: away_at,
            since_last_input: Some(Duration::from_secs(60)),
            settings: custom,
            ..input(away_at)
        });
        assert_eq!(schedule.state().take_break_active_ms, 0);
        assert!(!schedule.state().take_break_held);

        let back = away_at + ChronoDuration::seconds(5);
        let prepared = schedule.tick(TickInput {
            now: back,
            settings: custom,
            ..input(back)
        });
        assert_ne!(prepared.action, ReminderTick::PrepareHeld);
        let played = schedule.tick(TickInput {
            now: back + ChronoDuration::seconds(1),
            settings: custom,
            ..input(back)
        });
        assert_ne!(
            played.action,
            ReminderTick::Play {
                trigger: TRIGGER_TAKE_BREAK
            }
        );
    }

    #[test]
    fn take_a_break_wants_the_surface_in_the_last_two_seconds() {
        let start = utc(10, 0, 0);
        let mut saved = ReminderState::default();
        saved.take_break_active_ms = 60_000 - 1_500;
        saved.last_tick_utc_ms = Some(start.timestamp_millis());
        let schedule = ReminderSchedule::from_saved(saved);
        let mut custom = settings();
        custom.water_enabled = false;
        custom.break_active_minutes = 1;
        assert!(schedule.wants_surface_lead(
            &custom,
            start,
            ChronoDuration::seconds(2),
            false,
            false,
            false,
        ));
        assert!(!schedule.wants_surface_lead(
            &custom,
            start,
            ChronoDuration::seconds(2),
            false,
            false,
            true,
        ));
    }

    #[test]
    fn a_shorter_water_interval_moves_the_due_time_in() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.break_enabled = false;
        let start = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            ..input(start)
        });
        custom.water_minutes = 1;
        let later = start + ChronoDuration::seconds(1);
        schedule.tick(TickInput {
            now: later,
            settings: custom,
            ..input(later)
        });
        let due = schedule.state().water_next_due_utc_ms.unwrap();
        assert!(due <= (later + ChronoDuration::minutes(1)).timestamp_millis());
    }

    #[test]
    fn water_still_comes_during_pomodoro_work() {
        let mut schedule = ReminderSchedule::new();
        let mut custom = settings();
        custom.water_minutes = 1;
        custom.break_enabled = false;
        let start = utc(10, 0, 0);
        schedule.tick(TickInput {
            settings: custom,
            work_running: true,
            ..input(start)
        });
        let due = start + ChronoDuration::minutes(1);
        let result = schedule.tick(TickInput {
            now: due,
            settings: custom,
            work_running: true,
            ..input(due)
        });
        assert_eq!(
            result.action,
            ReminderTick::Play {
                trigger: TRIGGER_WATER
            }
        );
    }
}
