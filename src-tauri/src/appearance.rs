use serde::Serialize;

pub const TEST_CHARACTER_ID: &str = "fox";
pub const DEV_CHARACTER_ID: &str = "spider-man";
pub const CANCEL_WATCHDOG_MS: u64 = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Right,
    Left,
    BottomRight,
    BottomLeft,
}

impl Stage {
    pub const ALL: [Stage; 4] = [
        Self::Right,
        Self::Left,
        Self::BottomRight,
        Self::BottomLeft,
    ];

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
pub struct AppearanceStart {
    pub appearance_id: String,
    pub character_id: String,
    pub trigger: String,
    pub stage: Stage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceCancel {
    pub appearance_id: String,
    pub reason: String,
}

#[derive(Debug)]
pub struct AppearanceSession {
    phase: Phase,
    appearance_id: Option<String>,
    trigger: Option<String>,
    character_id: Option<String>,
    overlay_ready: bool,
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
            overlay_ready: false,
            next_seq: 0,
        }
    }

    #[cfg(test)]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    #[cfg(test)]
    pub fn appearance_id(&self) -> Option<&str> {
        self.appearance_id.as_deref()
    }

    pub fn is_idle(&self) -> bool {
        self.phase == Phase::Idle
    }

    #[cfg(any(debug_assertions, test))]
    pub fn is_presenting(&self) -> bool {
        self.phase == Phase::Presenting
    }

    pub fn is_overlay_ready(&self) -> bool {
        self.overlay_ready
    }

    pub fn active_trigger(&self) -> Option<&str> {
        self.trigger.as_deref()
    }

    pub fn active_character_id(&self) -> Option<&str> {
        self.character_id.as_deref()
    }

    pub fn mark_overlay_ready(&mut self) {
        self.overlay_ready = true;
    }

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

        Some(AppearanceStart {
            appearance_id,
            character_id: character_id.to_string(),
            trigger: trigger.to_string(),
            stage,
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
        if self.phase == Phase::Cancelling && self.appearance_id.as_deref() == Some(appearance_id)
        {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_is_ignored_until_overlay_is_ready() {
        let mut session = AppearanceSession::new();
        assert_eq!(session.try_start("tray.test", Stage::Right, TEST_CHARACTER_ID), None);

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
        assert!(
            session
                .try_start("tray.test", Stage::Right, TEST_CHARACTER_ID)
                .is_none()
        );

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
        })
        .unwrap();
        assert_eq!(json["stage"], "bottomRight");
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
}