use serde::Serialize;

pub const TEST_CHARACTER_ID: &str = "fox";
pub const CANCEL_WATCHDOG_MS: u64 = 2_000;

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

    pub fn mark_overlay_ready(&mut self) {
        self.overlay_ready = true;
    }

    pub fn try_start(&mut self) -> Option<AppearanceStart> {
        if !self.overlay_ready || self.phase != Phase::Idle {
            return None;
        }

        self.next_seq += 1;
        let appearance_id = format!("appearance-{}", self.next_seq);
        self.phase = Phase::Presenting;
        self.appearance_id = Some(appearance_id.clone());

        Some(AppearanceStart {
            appearance_id,
            character_id: TEST_CHARACTER_ID.to_string(),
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_is_ignored_until_overlay_is_ready() {
        let mut session = AppearanceSession::new();
        assert_eq!(session.try_start(), None);

        session.mark_overlay_ready();
        let start = session.try_start().expect("start after ready");
        assert_eq!(start.appearance_id, "appearance-1");
        assert_eq!(start.character_id, TEST_CHARACTER_ID);
        assert_eq!(session.phase(), Phase::Presenting);
    }

    #[test]
    fn second_start_is_ignored_while_presenting_or_cancelling() {
        let mut session = ready_session();
        let first = session.try_start().unwrap();
        assert!(session.try_start().is_none());

        session.try_send_away();
        assert_eq!(session.phase(), Phase::Cancelling);
        assert!(session.try_start().is_none());
        assert_eq!(session.appearance_id(), Some(first.appearance_id.as_str()));
    }

    #[test]
    fn send_away_is_ignored_outside_presenting() {
        let mut session = ready_session();
        assert!(session.try_send_away().is_none());

        let start = session.try_start().unwrap();
        let cancel = session.try_send_away().unwrap();
        assert_eq!(cancel.appearance_id, start.appearance_id);
        assert_eq!(cancel.reason, "tray-send-away");
        assert!(session.try_send_away().is_none());
    }

    #[test]
    fn matching_terminal_report_returns_to_idle() {
        let mut session = ready_session();
        let start = session.try_start().unwrap();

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
        let first = session.try_start().unwrap();
        session.report(&first.appearance_id, TerminalOutcome::Completed);

        let second = session.try_start().unwrap();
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
        let start = session.try_start().unwrap();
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
