use std::time::{Duration, Instant};

use serde::Serialize;

pub const TEST_CHARACTER_ID: &str = "fox";
pub const DEV_CHARACTER_ID: &str = "spider-man";
pub const CANCEL_WATCHDOG_MS: u64 = 2_000;
pub const SURFACE_LEAD: Duration = Duration::from_secs(2);
pub const FIRST_FRAME_BUDGET: Duration = Duration::from_secs(2);

pub fn frame_deadline_passed(due: Instant, now: Instant) -> bool {
    now.saturating_duration_since(due) >= FIRST_FRAME_BUDGET
}

fn trigger_label(trigger: &str) -> &'static str {
    match trigger {
        "tray.test" => "Make an appearance",
        "pomodoro.work_completed" => "Work completed",
        "pomodoro.break_completed" => "Break completed",
        "random.appearance" => "a random visit",
        "reminder.water" => "a water Reminder",
        "reminder.take_break" => "a take-a-break Reminder",
        "reminder.personal" => "a Personal reminder",
        _ => "A trigger",
    }
}

pub fn missed_appearance_message(trigger: &str) -> String {
    let name = trigger_label(trigger);
    format!(
        "Missed Appearance. {name} ({trigger}) did not put the Character on the Stage within 2 seconds."
    )
}

pub fn first_frame_message(trigger: &str, elapsed: Duration) -> String {
    let name = trigger_label(trigger);
    let millis = elapsed.as_millis();
    format!(
        "First frame. {name} ({trigger}) put the Character on the Stage in {}.{:03} seconds.",
        millis / 1000,
        millis % 1000
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Right,
    Left,
    BottomRight,
    BottomLeft,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Self::Right, Self::Left, Self::BottomRight, Self::BottomLeft];

    pub fn from_index(index: usize) -> Self {
        Self::ALL[index % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Presenting,
    Cancelling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalOutcome {
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalEffect {
    Ignored,
    ReturnedToIdle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderPayload {
    pub text: String,
    pub due: String,
    pub late: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceStart {
    pub appearance_id: String,
    pub character_id: String,
    pub trigger: String,
    pub stage: Stage,
    pub long_work: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<AppearancePreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder: Option<ReminderPayload>,
}

/// A visit drawn from the Settings form, before that Character is saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearancePreview {
    pub display_name: String,
    pub model_path: String,
    pub visit: Vec<String>,
    pub idle: String,
    pub talk: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub walk: Option<String>,
    pub talk_plays: u32,
    pub entrance_plays: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_plays: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceCancel {
    pub appearance_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeadAction {
    Leave,
    Prepare,
    Release,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BudgetCheck {
    Pending,
    Presented {
        count_random: bool,
        trigger: String,
        elapsed: Duration,
    },
    Missed {
        trigger: String,
    },
}

impl BudgetCheck {
    pub fn counts_random_presentation(&self) -> bool {
        matches!(
            self,
            Self::Presented {
                count_random: true,
                ..
            }
        )
    }

    pub fn missed_trigger(&self) -> Option<&str> {
        match self {
            Self::Missed { trigger } => Some(trigger.as_str()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BegunVisit {
    pub start: AppearanceStart,
    pub emit_now: bool,
}

#[derive(Debug)]
pub struct AppearanceSession {
    phase: Phase,
    appearance_id: Option<String>,
    trigger: Option<String>,
    character_id: Option<String>,
    stage: Option<Stage>,
    overlay_ready: bool,
    prepared: bool,
    surface_required: bool,
    frame_deadline: Option<Instant>,
    triggered_at: Option<Instant>,
    frame_seen: bool,
    count_random: bool,
    long_work: bool,
    preview: Option<AppearancePreview>,
    reminder: Option<ReminderPayload>,
    next_seq: u64,
}

impl Default for AppearanceSession {
    fn default() -> Self {
        Self::new()
    }
}

impl AppearanceSession {
    pub fn new() -> Self {
        Self {
            phase: Phase::Idle,
            appearance_id: None,
            trigger: None,
            character_id: None,
            stage: None,
            overlay_ready: false,
            prepared: false,
            surface_required: false,
            frame_deadline: None,
            triggered_at: None,
            frame_seen: false,
            count_random: false,
            long_work: false,
            preview: None,
            reminder: None,
            next_seq: 0,
        }
    }

    #[cfg(test)]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn appearance_id(&self) -> Option<&str> {
        self.appearance_id.as_deref()
    }

    pub fn is_idle(&self) -> bool {
        self.phase == Phase::Idle
    }

    pub fn is_presenting(&self) -> bool {
        self.phase == Phase::Presenting
    }

    #[cfg(test)]
    pub fn is_overlay_ready(&self) -> bool {
        self.overlay_ready
    }

    pub fn active_trigger(&self) -> Option<&str> {
        self.trigger.as_deref()
    }

    pub fn has_first_frame(&self) -> bool {
        self.frame_seen
    }

    pub fn active_character_id(&self) -> Option<&str> {
        self.character_id.as_deref()
    }

    #[cfg(test)]
    pub fn mark_overlay_ready(&mut self) {
        self.overlay_ready = true;
    }

    #[cfg(test)]
    pub fn surface_required(&self) -> bool {
        self.surface_required
    }

    pub fn clear_page_ready(&mut self) {
        self.overlay_ready = false;
    }

    pub fn on_surface_destroyed(&mut self) {
        self.overlay_ready = false;
        if self.phase == Phase::Idle {
            self.prepared = false;
            self.surface_required = false;
        }
    }

    pub fn cancel_prewarm(&mut self) {
        if self.phase == Phase::Idle && self.prepared {
            self.prepared = false;
            self.surface_required = false;
            self.overlay_ready = false;
        }
    }

    /// Prepare while Idle when a Pomodoro is inside its last 2 seconds, or a random
    /// deadline is inside that same lead. A visit already using the surface is left alone.
    pub fn consider_lead(
        &mut self,
        running: bool,
        snoozed: bool,
        remaining: Option<Duration>,
        random_hold: bool,
    ) -> LeadAction {
        if !self.is_idle() {
            return LeadAction::Leave;
        }

        let within_lead = random_hold
            || (running
                && !snoozed
                && remaining.is_some_and(|left| left > Duration::ZERO && left <= SURFACE_LEAD));
        if within_lead {
            if self.prepared {
                return LeadAction::Leave;
            }
            self.prepared = true;
            self.surface_required = true;
            return LeadAction::Prepare;
        }

        if self.prepared {
            self.prepared = false;
            self.surface_required = false;
            self.overlay_ready = false;
            return LeadAction::Release;
        }

        LeadAction::Leave
    }

    pub fn begin_visit(
        &mut self,
        trigger: &str,
        stage: Stage,
        character_id: &str,
        now: Instant,
        count_random: bool,
        long_work: bool,
    ) -> Option<BegunVisit> {
        self.begin_visit_with_reminder(
            trigger,
            stage,
            character_id,
            now,
            count_random,
            long_work,
            None,
        )
    }

    pub fn begin_visit_with_reminder(
        &mut self,
        trigger: &str,
        stage: Stage,
        character_id: &str,
        now: Instant,
        count_random: bool,
        long_work: bool,
        reminder: Option<ReminderPayload>,
    ) -> Option<BegunVisit> {
        self.begin_with(
            trigger,
            stage,
            character_id,
            now,
            count_random,
            long_work,
            None,
            reminder,
        )
    }

    pub fn begin_preview_visit(
        &mut self,
        trigger: &str,
        stage: Stage,
        character_id: &str,
        now: Instant,
        count_random: bool,
        long_work: bool,
        preview: AppearancePreview,
    ) -> Option<BegunVisit> {
        self.begin_with(
            trigger,
            stage,
            character_id,
            now,
            count_random,
            long_work,
            Some(preview),
            None,
        )
    }

    fn begin_with(
        &mut self,
        trigger: &str,
        stage: Stage,
        character_id: &str,
        now: Instant,
        count_random: bool,
        long_work: bool,
        preview: Option<AppearancePreview>,
        reminder: Option<ReminderPayload>,
    ) -> Option<BegunVisit> {
        if self.phase != Phase::Idle {
            return None;
        }

        self.next_seq += 1;
        let appearance_id = format!("appearance-{}", self.next_seq);
        self.phase = Phase::Presenting;
        self.appearance_id = Some(appearance_id.clone());
        self.trigger = Some(trigger.to_string());
        self.character_id = Some(character_id.to_string());
        self.stage = Some(stage);
        self.prepared = false;
        self.surface_required = true;
        self.frame_seen = false;
        self.frame_deadline = Some(now + FIRST_FRAME_BUDGET);
        self.triggered_at = Some(now);
        self.count_random = count_random;
        self.long_work = long_work;
        self.preview = preview.clone();
        self.reminder = reminder.clone();

        let start = AppearanceStart {
            appearance_id,
            character_id: character_id.to_string(),
            trigger: trigger.to_string(),
            stage,
            long_work: self.long_work,
            preview,
            reminder,
        };
        let emit_now = self.overlay_ready;
        Some(BegunVisit { start, emit_now })
    }

    pub fn note_page_ready(&mut self) -> Option<AppearanceStart> {
        if !self.surface_required {
            return None;
        }
        self.overlay_ready = true;
        if self.phase != Phase::Presenting || self.frame_seen {
            return None;
        }
        self.snapshot_start()
    }

    pub fn note_first_frame(&mut self, appearance_id: &str, now: Instant) -> BudgetCheck {
        if self.appearance_id.as_deref() != Some(appearance_id) || self.phase != Phase::Presenting {
            return BudgetCheck::Pending;
        }
        if self.frame_seen {
            return BudgetCheck::Pending;
        }
        let elapsed = self
            .triggered_at
            .map(|started| now.saturating_duration_since(started))
            .unwrap_or(Duration::ZERO);
        let trigger = self
            .trigger
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        let Some(deadline) = self.frame_deadline else {
            self.frame_seen = true;
            return BudgetCheck::Presented {
                count_random: self.count_random,
                trigger,
                elapsed,
            };
        };
        if now >= deadline {
            return self.miss();
        }
        self.frame_seen = true;
        BudgetCheck::Presented {
            count_random: self.count_random,
            trigger,
            elapsed,
        }
    }

    pub fn miss_unpresented(&mut self) -> BudgetCheck {
        if self.frame_seen || self.phase != Phase::Presenting {
            return BudgetCheck::Pending;
        }
        self.miss()
    }

    pub fn poll_budget(&mut self, now: Instant) -> BudgetCheck {
        if self.frame_seen || self.phase != Phase::Presenting {
            return BudgetCheck::Pending;
        }
        let Some(deadline) = self.frame_deadline else {
            return BudgetCheck::Pending;
        };
        if now < deadline {
            return BudgetCheck::Pending;
        }
        self.miss()
    }

    fn snapshot_start(&self) -> Option<AppearanceStart> {
        Some(AppearanceStart {
            appearance_id: self.appearance_id.clone()?,
            character_id: self.character_id.clone()?,
            trigger: self.trigger.clone()?,
            stage: self.stage?,
            long_work: self.long_work,
            preview: self.preview.clone(),
            reminder: self.reminder.clone(),
        })
    }

    fn miss(&mut self) -> BudgetCheck {
        let trigger = self
            .trigger
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        self.force_idle();
        BudgetCheck::Missed { trigger }
    }

    #[cfg(test)]
    pub fn try_start(
        &mut self,
        trigger: &str,
        stage: Stage,
        character_id: &str,
    ) -> Option<AppearanceStart> {
        if !self.overlay_ready || self.phase != Phase::Idle {
            return None;
        }

        self.next_seq += 1;
        let appearance_id = format!("appearance-{}", self.next_seq);
        self.phase = Phase::Presenting;
        self.appearance_id = Some(appearance_id.clone());
        self.trigger = Some(trigger.to_string());
        self.character_id = Some(character_id.to_string());
        self.stage = Some(stage);
        self.prepared = false;
        self.surface_required = true;
        self.frame_deadline = None;
        self.frame_seen = false;
        self.count_random = false;
        self.long_work = false;
        self.preview = None;
        self.reminder = None;

        Some(AppearanceStart {
            appearance_id,
            character_id: character_id.to_string(),
            trigger: trigger.to_string(),
            stage,
            long_work: false,
            preview: None,
            reminder: None,
        })
    }

    pub fn try_send_away(&mut self) -> Option<AppearanceCancel> {
        if self.phase != Phase::Presenting {
            return None;
        }

        let appearance_id = self.appearance_id.clone()?;
        self.phase = Phase::Cancelling;

        Some(AppearanceCancel {
            appearance_id,
            reason: "tray-send-away".to_string(),
        })
    }

    pub fn report(&mut self, appearance_id: &str, _outcome: TerminalOutcome) -> TerminalEffect {
        if self.appearance_id.as_deref() != Some(appearance_id) || self.phase == Phase::Idle {
            return TerminalEffect::Ignored;
        }

        self.force_idle();
        TerminalEffect::ReturnedToIdle
    }

    pub fn force_idle_if_cancelling(&mut self, appearance_id: &str) -> bool {
        if self.phase == Phase::Cancelling && self.appearance_id.as_deref() == Some(appearance_id) {
            self.force_idle();
            true
        } else {
            false
        }
    }

    fn force_idle(&mut self) {
        self.phase = Phase::Idle;
        self.appearance_id = None;
        self.trigger = None;
        self.character_id = None;
        self.stage = None;
        self.overlay_ready = false;
        self.prepared = false;
        self.surface_required = false;
        self.frame_deadline = None;
        self.triggered_at = None;
        self.frame_seen = false;
        self.count_random = false;
        self.long_work = false;
        self.preview = None;
        self.reminder = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_is_ignored_until_overlay_is_ready() {
        let mut session = AppearanceSession::new();
        assert_eq!(
            session.try_start("tray.test", Stage::Right, TEST_CHARACTER_ID),
            None
        );

        session.mark_overlay_ready();
        let start = session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .expect("start after ready");
        assert_eq!(start.appearance_id, "appearance-1");
        assert_eq!(start.character_id, TEST_CHARACTER_ID);
        assert_eq!(start.trigger, "tray.test");
        assert_eq!(start.stage, Stage::Right);
        assert_eq!(session.phase(), Phase::Presenting);
        assert!(session.is_presenting());
    }

    #[test]
    fn start_uses_the_selected_character_id() {
        let mut session = ready_session();
        let start = session
            .try_start("tray.test", Stage::Right, DEV_CHARACTER_ID)
            .expect("start with development character");
        assert_eq!(start.character_id, DEV_CHARACTER_ID);
    }

    #[test]
    fn second_start_is_ignored_while_presenting_or_cancelling() {
        let mut session = ready_session();
        let first = session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .unwrap();
        assert!(session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .is_none());

        session.try_send_away();
        assert_eq!(session.phase(), Phase::Cancelling);
        assert!(session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .is_none());
        assert_eq!(session.appearance_id(), Some(first.appearance_id.as_str()));
    }

    #[test]
    fn start_payload_serializes_stage_as_camel_case() {
        let json = serde_json::to_value(&AppearanceStart {
            appearance_id: "appearance-1".into(),
            character_id: "fox".into(),
            trigger: "random.appearance".into(),
            stage: Stage::BottomRight,
            long_work: false,
            preview: None,
            reminder: None,
        })
        .unwrap();
        assert_eq!(json["stage"], "bottomRight");
        assert!(json.get("preview").is_none());
        assert!(json.get("reminder").is_none());
    }

    #[test]
    fn a_preview_visit_keeps_the_model_until_the_overlay_is_ready() {
        let preview = AppearancePreview {
            display_name: "Pebble".into(),
            model_path: r"C:\models\pebble.glb".into(),
            visit: vec!["walk-on".into()],
            idle: "Rest".into(),
            talk: "Chat".into(),
            walk: Some("Swing".into()),
            talk_plays: 1,
            entrance_plays: 1,
            idle_plays: None,
        };
        let mut session = AppearanceSession::new();
        let begun = session
            .begin_preview_visit(
                "tray.test",
                Stage::Right,
                "preview",
                Instant::now(),
                false,
                false,
                preview.clone(),
            )
            .unwrap();
        assert_eq!(begun.start.preview, Some(preview.clone()));
        assert!(!begun.emit_now);
        let snapshot = session.note_page_ready().unwrap();
        assert_eq!(snapshot.preview, Some(preview));
        assert_eq!(snapshot.character_id, "preview");
        assert_eq!(snapshot.trigger, "tray.test");
    }

    #[test]
    fn random_index_wraps_across_all_stages() {
        assert_eq!(Stage::from_index(0), Stage::Right);
        assert_eq!(Stage::from_index(1), Stage::Left);
        assert_eq!(Stage::from_index(2), Stage::BottomRight);
        assert_eq!(Stage::from_index(3), Stage::BottomLeft);
        assert_eq!(Stage::from_index(4), Stage::Right);
    }

    #[test]
    fn send_away_is_ignored_outside_presenting() {
        let mut session = ready_session();
        assert!(session.try_send_away().is_none());

        let start = session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .unwrap();
        let cancel = session.try_send_away().unwrap();
        assert_eq!(cancel.appearance_id, start.appearance_id);
        assert_eq!(cancel.reason, "tray-send-away");
        assert!(session.try_send_away().is_none());
    }

    #[test]
    fn matching_terminal_report_returns_to_idle() {
        let mut session = ready_session();
        let start = session
            .try_start("pomodoro.work_completed", Stage::Right, TEST_CHARACTER_ID)
            .unwrap();

        assert_eq!(
            session.report(&start.appearance_id, TerminalOutcome::Completed),
            TerminalEffect::ReturnedToIdle
        );
        assert_eq!(session.phase(), Phase::Idle);
        assert_eq!(session.appearance_id(), None);
    }

    #[test]
    fn stale_terminal_report_is_ignored() {
        let mut session = ready_session();
        let first = session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .unwrap();
        session.report(&first.appearance_id, TerminalOutcome::Completed);
        session.mark_overlay_ready();

        let second = session
            .try_start("tray.test", Stage::Left, TEST_CHARACTER_ID)
            .unwrap();
        assert_eq!(second.stage, Stage::Left);
        assert_eq!(
            session.report(&first.appearance_id, TerminalOutcome::Completed),
            TerminalEffect::Ignored
        );
        assert_eq!(session.phase(), Phase::Presenting);
        assert_eq!(session.appearance_id(), Some(second.appearance_id.as_str()));
    }

    #[test]
    fn watchdog_only_clears_matching_cancelling_session() {
        let mut session = ready_session();
        let start = session
            .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
            .unwrap();
        session.try_send_away();

        assert!(!session.force_idle_if_cancelling("appearance-999"));
        assert_eq!(session.phase(), Phase::Cancelling);
        assert!(session.force_idle_if_cancelling(&start.appearance_id));
        assert_eq!(session.phase(), Phase::Idle);
    }

    fn ready_session() -> AppearanceSession {
        let mut session = AppearanceSession::new();
        session.mark_overlay_ready();
        session
    }

    #[test]
    fn prepares_only_inside_the_last_two_seconds_of_a_running_interval() {
        use crate::pomodoro::{IntervalPhase, Pomodoro, TimerStatus};
        use crate::settings::Settings;

        assert_eq!(SURFACE_LEAD, Duration::from_secs(2));

        let (t0, utc0) = (
            Instant::now(),
            std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000),
        );
        let mut timer = Pomodoro::new();
        assert!(timer.start(&Settings::default(), t0, utc0));
        let total_ms = timer.remaining_ms(t0).unwrap();
        let outside = t0 + Duration::from_millis((total_ms - 2_001) as u64);
        let inside = t0 + Duration::from_millis((total_ms - 2_000) as u64);
        let mut session = AppearanceSession::new();

        assert_eq!(
            session.consider_lead(timer.is_running(), false, remaining(&timer, outside), false),
            LeadAction::Leave
        );
        assert!(!session.surface_required());

        assert_eq!(
            session.consider_lead(timer.is_running(), false, remaining(&timer, inside), false),
            LeadAction::Prepare
        );
        assert!(session.surface_required());
        assert_eq!(
            session.consider_lead(timer.is_running(), false, remaining(&timer, inside), false),
            LeadAction::Leave
        );
        assert!(session.surface_required());

        let begun = session
            .begin_visit(
                "random.appearance",
                Stage::Right,
                TEST_CHARACTER_ID,
                inside,
                false,
                false,
            )
            .expect("first visit");
        assert!(session
            .begin_visit(
                "tray.test",
                Stage::Left,
                TEST_CHARACTER_ID,
                inside,
                false,
                false
            )
            .is_none());
        assert_eq!(
            session.consider_lead(true, false, Some(Duration::from_secs(1)), false),
            LeadAction::Leave
        );
        assert_eq!(
            session.appearance_id(),
            Some(begun.start.appearance_id.as_str())
        );

        session.report(&begun.start.appearance_id, TerminalOutcome::Cancelled);
        assert!(session.is_idle());
        assert!(!session.surface_required());

        assert_eq!(
            session.consider_lead(
                timer.is_running(),
                false,
                Some(Duration::from_millis(1_500)),
                false,
            ),
            LeadAction::Prepare
        );
        timer.snooze(60, utc0);
        let snoozed = timer
            .snapshot(inside, utc0 + Duration::from_secs(1))
            .snoozed;
        assert!(snoozed);
        assert!(timer.is_running());
        assert_eq!(timer.state().phase, IntervalPhase::Work);
        assert_eq!(
            session.consider_lead(
                timer.is_running(),
                snoozed,
                Some(Duration::from_secs(1)),
                false
            ),
            LeadAction::Release
        );
        assert!(!session.surface_required());

        let mut paused = Pomodoro::new();
        paused.start(&Settings::default(), t0, utc0);
        assert_eq!(
            session.consider_lead(true, false, Some(Duration::from_millis(1_500)), false),
            LeadAction::Prepare
        );
        paused.pause(inside);
        assert_eq!(paused.state().status, TimerStatus::Paused);
        assert_eq!(
            session.consider_lead(
                paused.is_running(),
                false,
                remaining(&paused, inside),
                false
            ),
            LeadAction::Release
        );
        assert!(!session.surface_required());
    }

    #[test]
    fn a_random_deadline_inside_the_lead_holds_the_surface() {
        let mut session = AppearanceSession::new();
        assert_eq!(
            session.consider_lead(false, false, None, true),
            LeadAction::Prepare
        );
        assert!(session.surface_required());
        assert_eq!(
            session.consider_lead(false, false, None, true),
            LeadAction::Leave
        );

        assert_eq!(
            session.consider_lead(true, false, Some(Duration::from_secs(1)), false),
            LeadAction::Leave
        );
        assert!(session.surface_required());

        assert_eq!(
            session.consider_lead(false, false, None, false),
            LeadAction::Release
        );
        assert!(!session.surface_required());
    }

    #[test]
    fn a_trigger_without_a_first_frame_within_two_seconds_is_missed() {
        use crate::pomodoro::{CompletionKind, IntervalPhase, Pomodoro, TimerStatus};
        use crate::settings::Settings;

        assert_eq!(FIRST_FRAME_BUDGET, Duration::from_secs(2));

        let (t0, utc0) = (
            Instant::now(),
            std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000),
        );
        let mut timer = Pomodoro::new();
        timer.start(&Settings::default(), t0, utc0);
        let finished = t0 + Duration::from_secs(25 * 60);
        let finished_utc = utc0 + Duration::from_secs(25 * 60);
        timer.tick(finished, finished_utc);
        assert_eq!(timer.state().status, TimerStatus::Ready);
        assert_eq!(timer.state().phase, IntervalPhase::Break);
        assert_eq!(timer.snapshot(finished, finished_utc).label, "Break ready");
        let kind = timer
            .take_dispatch(true, finished_utc)
            .expect("idle appearance takes the completion");
        assert_eq!(kind, CompletionKind::WorkCompleted);
        assert!(timer.state().pending.is_none());
        assert!(timer.state().snooze_until_utc_ms.is_none());

        let mut session = AppearanceSession::new();
        let begun = session
            .begin_visit(
                kind.trigger(),
                Stage::Right,
                TEST_CHARACTER_ID,
                finished,
                false,
                false,
            )
            .unwrap();
        assert!(session.surface_required());
        assert_eq!(
            session.poll_budget(finished + FIRST_FRAME_BUDGET - Duration::from_millis(1)),
            BudgetCheck::Pending
        );
        let missed = session.poll_budget(finished + FIRST_FRAME_BUDGET);
        assert_eq!(
            missed,
            BudgetCheck::Missed {
                trigger: kind.trigger().to_string(),
            }
        );
        assert!(missed.missed_trigger().is_some());
        assert!(!missed.counts_random_presentation());
        assert!(session.is_idle());
        assert!(!session.surface_required());
        assert_eq!(timer.state().status, TimerStatus::Ready);
        assert_eq!(timer.state().phase, IntervalPhase::Break);
        assert_eq!(timer.snapshot(finished, finished_utc).label, "Break ready");
        assert!(timer.state().snooze_until_utc_ms.is_none());
        let message = missed_appearance_message(kind.trigger());
        assert!(message.contains("Missed Appearance"));
        assert!(message.contains("Work completed"));
        assert!(message.contains(kind.trigger()));
        assert!(!message.contains("Snooze"));
        let tray_message = missed_appearance_message(crate::pomodoro::TRIGGER_TRAY_TEST);
        assert!(tray_message.contains("Make an appearance"));
        assert!(tray_message.contains(crate::pomodoro::TRIGGER_TRAY_TEST));

        let due = finished;
        assert!(!frame_deadline_passed(
            due,
            due + FIRST_FRAME_BUDGET - Duration::from_millis(1)
        ));
        assert!(frame_deadline_passed(due, due + FIRST_FRAME_BUDGET));
        assert!(frame_deadline_passed(
            due,
            due + FIRST_FRAME_BUDGET + Duration::from_millis(1)
        ));

        let mut late = AppearanceSession::new();
        let tray = late
            .begin_visit(
                crate::pomodoro::TRIGGER_TRAY_TEST,
                Stage::Right,
                TEST_CHARACTER_ID,
                finished,
                false,
                false,
            )
            .unwrap();
        let late_frame =
            late.note_first_frame(&tray.start.appearance_id, finished + FIRST_FRAME_BUDGET);
        assert_eq!(
            late_frame.missed_trigger(),
            Some(crate::pomodoro::TRIGGER_TRAY_TEST)
        );
        assert!(!late_frame.counts_random_presentation());
        assert!(!late.surface_required());
        let _ = begun;
    }

    #[test]
    fn a_missed_random_due_does_not_increment_the_presented_count() {
        use chrono::{DateTime, Duration as ChronoDuration, NaiveDate, Utc};

        use crate::random::{RandomSchedule, RandomState, RandomTick, TRIGGER_RANDOM};
        use crate::settings::Settings;

        fn utc(hour: u32, minute: u32) -> DateTime<Utc> {
            DateTime::from_naive_utc_and_offset(
                NaiveDate::from_ymd_opt(2026, 9, 6)
                    .unwrap()
                    .and_hms_opt(hour, minute, 0)
                    .unwrap(),
                Utc,
            )
        }
        let offset = chrono::FixedOffset::east_opt(0).unwrap();
        let settings = Settings::default();
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(10, 0);
        schedule.tick(
            &settings,
            now,
            offset,
            crate::random::Constraints {
                appearance_busy: false,
                work_running: false,
                snoozed: false,
            },
        );
        let due = now + ChronoDuration::minutes(40);
        assert_eq!(
            schedule.tick(
                &settings,
                due,
                offset,
                crate::random::Constraints {
                    appearance_busy: false,
                    work_running: false,
                    snoozed: false,
                },
            ),
            RandomTick::Present
        );

        let started = Instant::now();
        let mut session = AppearanceSession::new();
        let begun = session
            .begin_visit(
                TRIGGER_RANDOM,
                Stage::Left,
                TEST_CHARACTER_ID,
                started,
                true,
                false,
            )
            .unwrap();
        schedule.accept_due(&settings, due, offset);
        assert_eq!(schedule.state().presented_count, 0);

        let missed = session.poll_budget(started + FIRST_FRAME_BUDGET);
        assert_eq!(missed.missed_trigger(), Some(TRIGGER_RANDOM));
        schedule.record_presentation(missed.counts_random_presentation(), due, offset);
        assert_eq!(schedule.state().presented_count, 0);
        assert!(!session.surface_required());
        assert!(session.is_idle());

        let mut shown = AppearanceSession::new();
        let shown_visit = shown
            .begin_visit(
                TRIGGER_RANDOM,
                Stage::Right,
                TEST_CHARACTER_ID,
                started,
                true,
                false,
            )
            .unwrap();
        let presented = shown.note_first_frame(
            &shown_visit.start.appearance_id,
            started + Duration::from_millis(1_500),
        );
        assert!(presented.counts_random_presentation());
        schedule.record_presentation(presented.counts_random_presentation(), due, offset);
        assert_eq!(schedule.state().presented_count, 1);
        let duplicate = shown.note_first_frame(
            &shown_visit.start.appearance_id,
            started + Duration::from_millis(1_600),
        );
        schedule.record_presentation(duplicate.counts_random_presentation(), due, offset);
        assert_eq!(schedule.state().presented_count, 1);
        assert!(shown.surface_required());
        let _ = begun;
    }

    #[test]
    fn a_first_frame_names_the_trigger_and_the_elapsed_time() {
        let started = Instant::now();
        let mut session = AppearanceSession::new();
        let begun = session
            .begin_visit(
                "tray.test",
                Stage::Right,
                TEST_CHARACTER_ID,
                started,
                false,
                false,
            )
            .unwrap();
        let presented = session.note_first_frame(
            &begun.start.appearance_id,
            started + Duration::from_millis(1_204),
        );
        assert_eq!(
            presented,
            BudgetCheck::Presented {
                count_random: false,
                trigger: "tray.test".to_string(),
                elapsed: Duration::from_millis(1_204),
            }
        );
        assert_eq!(
            first_frame_message("tray.test", Duration::from_millis(1_204)),
            "First frame. Make an appearance (tray.test) put the Character on the Stage in 1.204 seconds."
        );
        assert_eq!(
            first_frame_message("random.appearance", Duration::from_millis(40)),
            "First frame. a random visit (random.appearance) put the Character on the Stage in 0.040 seconds."
        );
    }

    #[test]
    fn returning_to_idle_does_not_leave_the_surface_required() {
        for outcome in [
            TerminalOutcome::Completed,
            TerminalOutcome::Cancelled,
            TerminalOutcome::Failed,
        ] {
            let mut session = AppearanceSession::new();
            let begun = session
                .begin_visit(
                    "tray.test",
                    Stage::Right,
                    TEST_CHARACTER_ID,
                    Instant::now(),
                    false,
                    false,
                )
                .unwrap();
            assert!(session.surface_required());
            assert_eq!(
                session.report(&begun.start.appearance_id, outcome),
                TerminalEffect::ReturnedToIdle
            );
            assert!(session.is_idle());
            assert!(!session.surface_required());
            session.on_surface_destroyed();
            assert!(!session.surface_required());
            assert!(!session.is_overlay_ready());
        }
    }

    fn remaining(timer: &crate::pomodoro::Pomodoro, now: Instant) -> Option<Duration> {
        timer
            .remaining_ms(now)
            .map(|ms| Duration::from_millis(ms.max(0) as u64))
    }
}
