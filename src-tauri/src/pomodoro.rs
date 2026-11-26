use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::settings::Settings;

pub const TIMER_SCHEMA_VERSION: u32 = 1;
pub const GRACE_MS: i64 = 5 * 60 * 1000;
pub const SLEEP_DETECT_MS: i64 = 2_000;

pub const TRIGGER_TRAY_TEST: &str = "tray.test";
pub const TRIGGER_WORK_COMPLETED: &str = "pomodoro.work_completed";
pub const TRIGGER_BREAK_COMPLETED: &str = "pomodoro.break_completed";
pub const LONG_WORK_MINUTES: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IntervalPhase {
    Work,
    Break,
}

impl IntervalPhase {
    pub fn opposite(self) -> Self {
        match self {
            Self::Work => Self::Break,
            Self::Break => Self::Work,
        }
    }

    pub fn noun(self) -> &'static str {
        match self {
            Self::Work => "Work",
            Self::Break => "Break",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerStatus {
    Ready,
    Running,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CompletionKind {
    WorkCompleted,
    BreakCompleted,
}

impl CompletionKind {
    pub fn trigger(self) -> &'static str {
        match self {
            Self::WorkCompleted => TRIGGER_WORK_COMPLETED,
            Self::BreakCompleted => TRIGGER_BREAK_COMPLETED,
        }
    }

    fn from_phase(phase: IntervalPhase) -> Self {
        match phase {
            IntervalPhase::Work => Self::WorkCompleted,
            IntervalPhase::Break => Self::BreakCompleted,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingCompletion {
    pub kind: CompletionKind,
    pub accepted_at_utc_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerState {
    pub schema_version: u32,
    pub phase: IntervalPhase,
    pub status: TimerStatus,
    pub duration_minutes: u32,
    pub deadline_utc_ms: Option<i64>,
    pub remaining_ms: Option<i64>,
    pub snooze_until_utc_ms: Option<i64>,
    pub pending: Option<PendingCompletion>,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            schema_version: TIMER_SCHEMA_VERSION,
            phase: IntervalPhase::Work,
            status: TimerStatus::Ready,
            duration_minutes: crate::settings::DEFAULT_WORK_MINUTES,
            deadline_utc_ms: None,
            remaining_ms: None,
            snooze_until_utc_ms: None,
            pending: None,
        }
    }
}

impl TimerState {
    pub fn validated_or_default(self) -> Self {
        if self.schema_version != TIMER_SCHEMA_VERSION {
            return Self::default();
        }

        match self.status {
            TimerStatus::Ready => Self {
                deadline_utc_ms: None,
                remaining_ms: None,
                ..self
            },
            TimerStatus::Paused => {
                if self.remaining_ms.is_some() {
                    Self {
                        deadline_utc_ms: None,
                        ..self
                    }
                } else {
                    Self::default()
                }
            }
            TimerStatus::Running => {
                if self.deadline_utc_ms.is_some() {
                    self
                } else {
                    Self::default()
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSnapshot {
    pub phase: IntervalPhase,
    pub status: TimerStatus,
    pub duration_minutes: u32,
    pub remaining_ms: Option<i64>,
    pub snoozed: bool,
    pub snooze_until_utc_ms: Option<i64>,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickOutcome {
    None,
    Completed(CompletionKind),
}

#[derive(Debug)]
pub struct Pomodoro {
    state: TimerState,
    started_instant: Option<Instant>,
    remaining_at_start: Option<Duration>,
    last_wall_ms: Option<i64>,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self::new()
    }
}

impl Pomodoro {
    pub fn new() -> Self {
        Self::from_state(TimerState::default())
    }

    pub fn from_saved(state: TimerState, now_instant: Instant, now_utc: SystemTime) -> Self {
        let mut pomodoro = Self::from_state(state.validated_or_default());
        pomodoro.expire_snooze(now_utc);
        pomodoro.expire_pending(now_utc);
        if pomodoro.state.status == TimerStatus::Running {
            pomodoro.recover_running(now_instant, now_utc);
        }
        pomodoro
    }

    fn from_state(state: TimerState) -> Self {
        Self {
            state,
            started_instant: None,
            remaining_at_start: None,
            last_wall_ms: None,
        }
    }

    pub fn state(&self) -> &TimerState {
        &self.state
    }

    pub fn is_running(&self) -> bool {
        self.state.status == TimerStatus::Running
    }

    pub fn is_running_work(&self) -> bool {
        self.state.status == TimerStatus::Running && self.state.phase == IntervalPhase::Work
    }

    pub fn start(
        &mut self,
        settings: &Settings,
        now_instant: Instant,
        now_utc: SystemTime,
    ) -> bool {
        self.expire_snooze(now_utc);
        match self.state.status {
            TimerStatus::Ready => {
                self.state.pending = None;
                let minutes = settings.duration_for(self.state.phase);
                let remaining = Duration::from_secs(u64::from(minutes) * 60);
                self.begin_running(minutes, remaining, now_instant, now_utc);
                true
            }
            TimerStatus::Paused => {
                let remaining_ms = self.state.remaining_ms.unwrap_or(0).max(0) as u64;
                let remaining = Duration::from_millis(remaining_ms);
                if remaining.is_zero() {
                    self.complete(now_utc, true);
                    return true;
                }
                let minutes = self.state.duration_minutes.max(1);
                self.begin_running(minutes, remaining, now_instant, now_utc);
                true
            }
            TimerStatus::Running => false,
        }
    }

    pub fn pause(&mut self, now_instant: Instant) -> bool {
        if self.state.status != TimerStatus::Running {
            return false;
        }

        let remaining = self
            .remaining_duration(now_instant)
            .unwrap_or(Duration::ZERO);
        self.state.status = TimerStatus::Paused;
        self.state.deadline_utc_ms = None;
        self.state.remaining_ms = Some(remaining.as_millis() as i64);
        self.started_instant = None;
        self.remaining_at_start = None;
        self.last_wall_ms = None;
        true
    }

    pub fn reset(&mut self) -> bool {
        let already_ready_work = self.state.status == TimerStatus::Ready
            && self.state.phase == IntervalPhase::Work
            && self.state.pending.is_none();
        self.state = TimerState::default();
        self.started_instant = None;
        self.remaining_at_start = None;
        self.last_wall_ms = None;
        !already_ready_work
    }

    pub fn snooze(&mut self, minutes: u32, now_utc: SystemTime) {
        let until = to_utc_ms(now_utc).saturating_add(i64::from(minutes) * 60_000);
        self.state.snooze_until_utc_ms = Some(until);
        self.state.pending = None;
    }

    pub fn resume_appearances(&mut self) {
        self.state.snooze_until_utc_ms = None;
    }

    pub fn drop_pending(&mut self) -> bool {
        self.state.pending.take().is_some()
    }

    pub fn tick(&mut self, now_instant: Instant, now_utc: SystemTime) -> TickOutcome {
        self.expire_snooze(now_utc);
        self.expire_pending(now_utc);

        if self.state.status != TimerStatus::Running {
            return TickOutcome::None;
        }

        if let (Some(started), Some(remaining_at_start)) =
            (self.started_instant, self.remaining_at_start)
        {
            if now_instant.saturating_duration_since(started) >= remaining_at_start {
                return self.complete(now_utc, true);
            }
        }

        let now_ms = to_utc_ms(now_utc);
        if let Some(last) = self.last_wall_ms {
            if now_ms.saturating_sub(last) >= SLEEP_DETECT_MS {
                return self.recover_running(now_instant, now_utc);
            }
        }
        self.last_wall_ms = Some(now_ms);
        TickOutcome::None
    }

    pub fn take_dispatch(
        &mut self,
        appearance_idle: bool,
        now_utc: SystemTime,
    ) -> Option<CompletionKind> {
        self.expire_snooze(now_utc);
        self.expire_pending(now_utc);

        if self.state.pending.is_none() || self.is_snoozed(now_utc) || !appearance_idle {
            return None;
        }

        self.state.pending.take().map(|pending| pending.kind)
    }

    pub fn snapshot(&self, now_instant: Instant, now_utc: SystemTime) -> TimerSnapshot {
        let remaining_ms = self.remaining_ms(now_instant);
        TimerSnapshot {
            phase: self.state.phase,
            status: self.state.status,
            duration_minutes: self.state.duration_minutes,
            remaining_ms,
            snoozed: self.is_snoozed(now_utc),
            snooze_until_utc_ms: self.state.snooze_until_utc_ms,
            label: status_label(self.state.phase, self.state.status, remaining_ms),
        }
    }

    pub fn remaining_ms(&self, now_instant: Instant) -> Option<i64> {
        match self.state.status {
            TimerStatus::Ready => None,
            TimerStatus::Paused => self.state.remaining_ms,
            TimerStatus::Running => self
                .remaining_duration(now_instant)
                .map(|duration| duration.as_millis() as i64),
        }
    }

    fn remaining_duration(&self, now_instant: Instant) -> Option<Duration> {
        let remaining_at_start = self.remaining_at_start?;
        let started = self.started_instant?;
        Some(remaining_at_start.saturating_sub(now_instant.saturating_duration_since(started)))
    }

    fn begin_running(
        &mut self,
        duration_minutes: u32,
        remaining: Duration,
        now_instant: Instant,
        now_utc: SystemTime,
    ) {
        let now_ms = to_utc_ms(now_utc);
        self.state.status = TimerStatus::Running;
        self.state.duration_minutes = duration_minutes;
        self.state.remaining_ms = Some(remaining.as_millis() as i64);
        self.state.deadline_utc_ms = Some(now_ms.saturating_add(remaining.as_millis() as i64));
        self.started_instant = Some(now_instant);
        self.remaining_at_start = Some(remaining);
        self.last_wall_ms = Some(now_ms);
    }

    fn recover_running(&mut self, now_instant: Instant, now_utc: SystemTime) -> TickOutcome {
        let Some(deadline_ms) = self.state.deadline_utc_ms else {
            self.state = TimerState::default();
            self.started_instant = None;
            self.remaining_at_start = None;
            self.last_wall_ms = None;
            return TickOutcome::None;
        };

        let now_ms = to_utc_ms(now_utc);
        if now_ms < deadline_ms {
            let remaining = Duration::from_millis((deadline_ms - now_ms) as u64);
            self.begin_running(
                self.state.duration_minutes.max(1),
                remaining,
                now_instant,
                now_utc,
            );
            TickOutcome::None
        } else {
            let overdue = now_ms - deadline_ms;
            self.complete_at(now_utc, overdue <= GRACE_MS, deadline_ms)
        }
    }

    fn complete(&mut self, now_utc: SystemTime, appearance_eligible: bool) -> TickOutcome {
        self.complete_at(now_utc, appearance_eligible, to_utc_ms(now_utc))
    }

    fn complete_at(
        &mut self,
        now_utc: SystemTime,
        appearance_eligible: bool,
        due_utc_ms: i64,
    ) -> TickOutcome {
        let completed_phase = self.state.phase;
        let kind = CompletionKind::from_phase(completed_phase);
        let snoozed = self.is_snoozed(now_utc);
        self.state.phase = completed_phase.opposite();
        self.state.status = TimerStatus::Ready;
        self.state.deadline_utc_ms = None;
        self.state.remaining_ms = None;
        self.started_instant = None;
        self.remaining_at_start = None;
        self.last_wall_ms = None;

        if appearance_eligible && !snoozed {
            self.state.pending = Some(PendingCompletion {
                kind,
                accepted_at_utc_ms: due_utc_ms,
            });
        } else {
            self.state.pending = None;
        }

        TickOutcome::Completed(kind)
    }

    fn expire_snooze(&mut self, now_utc: SystemTime) {
        if let Some(until) = self.state.snooze_until_utc_ms {
            if to_utc_ms(now_utc) >= until {
                self.state.snooze_until_utc_ms = None;
            }
        }
    }

    fn expire_pending(&mut self, now_utc: SystemTime) {
        if let Some(pending) = &self.state.pending {
            if to_utc_ms(now_utc) - pending.accepted_at_utc_ms > GRACE_MS {
                self.state.pending = None;
            }
        }
    }

    fn is_snoozed(&self, now_utc: SystemTime) -> bool {
        self.state
            .snooze_until_utc_ms
            .is_some_and(|until| to_utc_ms(now_utc) < until)
    }
}

pub fn status_label(
    phase: IntervalPhase,
    status: TimerStatus,
    remaining_ms: Option<i64>,
) -> String {
    match status {
        TimerStatus::Ready => format!("{} ready", phase.noun()),
        TimerStatus::Running => format!(
            "{} {}",
            phase.noun(),
            format_mmss(remaining_ms.unwrap_or(0))
        ),
        TimerStatus::Paused => format!(
            "{} paused {}",
            phase.noun(),
            format_mmss(remaining_ms.unwrap_or(0))
        ),
    }
}

pub fn format_mmss(ms: i64) -> String {
    let total_seconds = (ms / 1000).max(0);
    format!("{:02}:{:02}", total_seconds / 60, total_seconds % 60)
}

pub fn format_snooze_action(minutes: u32) -> String {
    if minutes % 60 == 0 {
        let hours = minutes / 60;
        if hours == 1 {
            "Snooze appearances for 1 hour".into()
        } else {
            format!("Snooze appearances for {hours} hours")
        }
    } else {
        format!("Snooze appearances for {minutes} minutes")
    }
}

pub fn system_time_from_utc_ms(ms: i64) -> SystemTime {
    if ms <= 0 {
        return UNIX_EPOCH;
    }
    UNIX_EPOCH + Duration::from_millis(ms as u64)
}

pub fn to_utc_ms(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_millis() as i64,
        Err(error) => -(error.duration().as_millis() as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn clocks() -> (Instant, SystemTime) {
        (
            Instant::now(),
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000),
        )
    }

    fn settings() -> Settings {
        Settings::default()
    }

    #[test]
    fn start_snapshots_configured_duration() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        let mut custom = settings();
        custom.work_minutes = 40;
        assert!(timer.start(&custom, t0, utc0));
        assert_eq!(timer.state().status, TimerStatus::Running);
        assert_eq!(timer.state().duration_minutes, 40);
        assert_eq!(timer.remaining_ms(t0), Some(40 * 60_000));
    }

    #[test]
    fn duration_edits_do_not_change_a_running_interval() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let mut later = settings();
        later.work_minutes = 10;
        assert!(!timer.start(&later, t0 + Duration::from_secs(30), utc0));
        assert_eq!(timer.state().duration_minutes, 25);
    }

    #[test]
    fn pause_freezes_remaining_and_resume_uses_it() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let t1 = t0 + Duration::from_secs(10 * 60);
        timer.pause(t1);
        assert_eq!(timer.state().status, TimerStatus::Paused);
        assert_eq!(timer.remaining_ms(t1), Some(15 * 60_000));

        let utc1 = utc0 + Duration::from_secs(10 * 60);
        timer.start(&settings(), t1, utc1);
        assert_eq!(timer.state().status, TimerStatus::Running);
        assert_eq!(timer.remaining_ms(t1), Some(15 * 60_000));
    }

    #[test]
    fn work_completion_becomes_ready_break_with_pending_trigger() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let outcome = timer.tick(
            t0 + Duration::from_secs(25 * 60),
            utc0 + Duration::from_secs(25 * 60),
        );
        assert_eq!(
            outcome,
            TickOutcome::Completed(CompletionKind::WorkCompleted)
        );
        assert_eq!(timer.state().phase, IntervalPhase::Break);
        assert_eq!(timer.state().status, TimerStatus::Ready);
        assert_eq!(
            timer.state().pending.as_ref().map(|pending| pending.kind),
            Some(CompletionKind::WorkCompleted)
        );
    }

    #[test]
    fn break_completion_returns_to_ready_work() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.state.phase = IntervalPhase::Break;
        timer.start(&settings(), t0, utc0);
        let outcome = timer.tick(
            t0 + Duration::from_secs(5 * 60),
            utc0 + Duration::from_secs(5 * 60),
        );
        assert_eq!(
            outcome,
            TickOutcome::Completed(CompletionKind::BreakCompleted)
        );
        assert_eq!(timer.state().phase, IntervalPhase::Work);
        assert_eq!(timer.state().status, TimerStatus::Ready);
    }

    #[test]
    fn snooze_drops_completion_appearance_and_existing_pending() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        timer.snooze(60, utc0);
        let outcome = timer.tick(
            t0 + Duration::from_secs(25 * 60),
            utc0 + Duration::from_secs(25 * 60),
        );
        assert_eq!(
            outcome,
            TickOutcome::Completed(CompletionKind::WorkCompleted)
        );
        assert!(timer.state().pending.is_none());
        assert_eq!(timer.state().phase, IntervalPhase::Break);
    }

    #[test]
    fn starting_the_next_interval_drops_pending() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        timer.tick(
            t0 + Duration::from_secs(25 * 60),
            utc0 + Duration::from_secs(25 * 60),
        );
        assert!(timer.state().pending.is_some());
        timer.start(&settings(), t0, utc0);
        assert!(timer.state().pending.is_none());
        assert_eq!(timer.state().phase, IntervalPhase::Break);
        assert_eq!(timer.state().status, TimerStatus::Running);
    }

    #[test]
    fn reset_returns_to_ready_work_without_pending() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        timer.tick(
            t0 + Duration::from_secs(25 * 60),
            utc0 + Duration::from_secs(25 * 60),
        );
        assert!(timer.reset());
        assert_eq!(timer.state().phase, IntervalPhase::Work);
        assert_eq!(timer.state().status, TimerStatus::Ready);
        assert!(timer.state().pending.is_none());
    }

    #[test]
    fn a_recovered_completion_stays_due_at_the_original_deadline() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let deadline = timer.state().deadline_utc_ms.unwrap();
        let restored = timer.state().clone();
        let resume_utc = from_ms(deadline + 90_000);
        let restored_timer = Pomodoro::from_saved(restored, t0, resume_utc);
        assert_eq!(restored_timer.state().phase, IntervalPhase::Break);
        assert_eq!(restored_timer.state().status, TimerStatus::Ready);
        assert_eq!(
            restored_timer
                .state()
                .pending
                .as_ref()
                .map(|pending| pending.accepted_at_utc_ms),
            Some(deadline)
        );
    }

    #[test]
    fn overdue_within_grace_keeps_a_catch_up_appearance() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let deadline = timer.state().deadline_utc_ms.unwrap();
        let restored = timer.state().clone();
        let resume_utc = from_ms(deadline + GRACE_MS);
        let restored_timer = Pomodoro::from_saved(restored, t0, resume_utc);
        assert_eq!(restored_timer.state().phase, IntervalPhase::Break);
        assert_eq!(
            restored_timer
                .state()
                .pending
                .as_ref()
                .map(|pending| pending.kind),
            Some(CompletionKind::WorkCompleted)
        );
    }

    #[test]
    fn overdue_beyond_grace_completes_silently() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let deadline = timer.state().deadline_utc_ms.unwrap();
        let restored = timer.state().clone();
        let resume_utc = from_ms(deadline + GRACE_MS + 1);
        let restored_timer = Pomodoro::from_saved(restored, t0, resume_utc);
        assert_eq!(restored_timer.state().phase, IntervalPhase::Break);
        assert_eq!(restored_timer.state().status, TimerStatus::Ready);
        assert!(restored_timer.state().pending.is_none());
    }

    #[test]
    fn restart_before_deadline_continues_from_wall_clock_remaining() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let deadline = timer.state().deadline_utc_ms.unwrap();
        let restored = timer.state().clone();
        let resume_utc = from_ms(deadline - 90_000);
        let restored_timer = Pomodoro::from_saved(restored, t0, resume_utc);
        assert_eq!(restored_timer.state().status, TimerStatus::Running);
        assert_eq!(restored_timer.remaining_ms(t0), Some(90_000));
    }

    #[test]
    fn sleep_jump_counts_elapsed_wall_time() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let t1 = t0 + Duration::from_millis(250);
        let utc1 = utc0 + Duration::from_secs(25 * 60);
        let outcome = timer.tick(t1, utc1);
        assert_eq!(
            outcome,
            TickOutcome::Completed(CompletionKind::WorkCompleted)
        );
    }

    #[test]
    fn small_wall_clock_edits_do_not_finish_an_awake_interval() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        let t1 = t0 + Duration::from_secs(1);
        let utc_awake_edit = utc0 + Duration::from_millis(1_500);
        let outcome = timer.tick(t1, utc_awake_edit);
        assert_eq!(outcome, TickOutcome::None);
        assert_eq!(timer.state().status, TimerStatus::Running);
    }

    #[test]
    fn take_dispatch_is_at_most_once_and_waits_until_the_appearance_is_idle() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        timer.tick(
            t0 + Duration::from_secs(25 * 60),
            utc0 + Duration::from_secs(25 * 60),
        );

        assert!(timer.take_dispatch(false, utc0).is_none());
        assert!(timer.state().pending.is_some());

        assert_eq!(
            timer.take_dispatch(true, utc0),
            Some(CompletionKind::WorkCompleted)
        );
        assert!(timer.state().pending.is_none());
        assert!(timer.take_dispatch(true, utc0).is_none());
    }

    #[test]
    fn pending_expires_after_grace() {
        let (t0, utc0) = clocks();
        let mut timer = Pomodoro::new();
        timer.start(&settings(), t0, utc0);
        timer.tick(
            t0 + Duration::from_secs(25 * 60),
            utc0 + Duration::from_secs(25 * 60),
        );
        let later =
            utc0 + Duration::from_secs(25 * 60) + Duration::from_millis((GRACE_MS + 1) as u64);
        timer.tick(t0, later);
        assert!(timer.state().pending.is_none());
    }

    #[test]
    fn corrupt_or_unknown_schema_resets_to_ready_work() {
        let (t0, utc0) = clocks();
        let mut bad = TimerState::default();
        bad.schema_version = 9;
        bad.phase = IntervalPhase::Break;
        let timer = Pomodoro::from_saved(bad, t0, utc0);
        assert_eq!(timer.state().phase, IntervalPhase::Work);
        assert_eq!(timer.state().status, TimerStatus::Ready);
    }

    fn from_ms(ms: i64) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(ms as u64)
    }
}
