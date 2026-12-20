//! Recent visits: seven days of Triggers and their Visit outcomes, kept on
//! this computer.

use std::path::Path;

use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::persist::{self, PersistError};

pub const RECENT_VISITS_FILE: &str = "recent-visits.json";
pub const RECENT_VISITS_SCHEMA_VERSION: u32 = 1;
const KEEP_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VisitOutcome {
    Presented,
    Missed,
    Dropped,
    Merged,
    Silenced,
    Replaced,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentVisit {
    pub at_utc_ms: i64,
    pub trigger: String,
    pub outcome: VisitOutcome,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecentVisitsFile {
    schema_version: u32,
    visits: Vec<RecentVisit>,
}

impl Default for RecentVisitsFile {
    fn default() -> Self {
        Self {
            schema_version: RECENT_VISITS_SCHEMA_VERSION,
            visits: Vec::new(),
        }
    }
}

pub fn recent_visits_path(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join(RECENT_VISITS_FILE)
}

pub fn record(data_dir: &Path, trigger: &str, outcome: VisitOutcome, reason: &str) {
    record_labeled(data_dir, trigger, outcome, reason, None);
}

pub fn record_labeled(
    data_dir: &Path,
    trigger: &str,
    outcome: VisitOutcome,
    reason: &str,
    label: Option<&str>,
) {
    record_at_labeled(
        data_dir,
        Utc::now().timestamp_millis(),
        trigger,
        outcome,
        reason,
        label,
    );
}

pub fn record_at(
    data_dir: &Path,
    at_utc_ms: i64,
    trigger: &str,
    outcome: VisitOutcome,
    reason: &str,
) {
    record_at_labeled(data_dir, at_utc_ms, trigger, outcome, reason, None);
}

fn record_at_labeled(
    data_dir: &Path,
    at_utc_ms: i64,
    trigger: &str,
    outcome: VisitOutcome,
    reason: &str,
    label: Option<&str>,
) {
    let mut file = load(data_dir);
    file.visits.push(RecentVisit {
        at_utc_ms,
        trigger: trigger.to_string(),
        outcome,
        reason: reason.to_string(),
        label: label.map(str::to_string),
    });
    prune(&mut file, at_utc_ms);
    if let Err(error) = persist::write_json(&recent_visits_path(data_dir), &file) {
        eprintln!("failed to persist Recent visits: {error}");
    }
}

pub fn list(data_dir: &Path) -> Vec<RecentVisit> {
    let mut file = load(data_dir);
    prune(&mut file, Utc::now().timestamp_millis());
    file.visits.sort_by(|left, right| right.at_utc_ms.cmp(&left.at_utc_ms));
    file.visits
}

fn load(data_dir: &Path) -> RecentVisitsFile {
    match persist::read_json(&recent_visits_path(data_dir)) {
        Ok(file) => {
            let file: RecentVisitsFile = file;
            if file.schema_version != RECENT_VISITS_SCHEMA_VERSION {
                RecentVisitsFile::default()
            } else {
                file
            }
        }
        Err(PersistError::Io(_)) | Err(PersistError::Json(_)) => RecentVisitsFile::default(),
    }
}

fn prune(file: &mut RecentVisitsFile, now_utc_ms: i64) {
    let cutoff = now_utc_ms - Duration::days(KEEP_DAYS).num_milliseconds();
    file.visits.retain(|visit| visit.at_utc_ms >= cutoff);
}

#[tauri::command]
pub fn get_recent_visits(app: AppHandle) -> Vec<RecentVisit> {
    let runtime = app.state::<crate::Runtime>();
    list(&runtime.data_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_dir() -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aside-visits-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_recorded_visit_is_listed_newest_first() {
        let dir = unique_dir();
        let now = Utc::now().timestamp_millis();
        record_at(&dir, now - 1_000, "tray.test", VisitOutcome::Presented, "The Character reached the Stage.");
        record_at(&dir, now, "reminder.water", VisitOutcome::Dropped, "Snooze was on.");
        let visits = list(&dir);
        assert_eq!(visits.len(), 2);
        assert_eq!(visits[0].trigger, "reminder.water");
        assert_eq!(visits[0].outcome, VisitOutcome::Dropped);
        assert_eq!(visits[1].outcome, VisitOutcome::Presented);
    }

    #[test]
    fn a_personal_reminder_row_keeps_its_text_and_old_rows_still_load() {
        let dir = unique_dir();
        let now = Utc::now().timestamp_millis();
        record_at_labeled(
            &dir,
            now,
            "reminder.personal",
            VisitOutcome::Presented,
            "The Character reached the Stage.",
            Some("Call mom"),
        );
        let visits = list(&dir);
        assert_eq!(visits[0].label.as_deref(), Some("Call mom"));

        let path = recent_visits_path(&dir);
        std::fs::write(
            &path,
            format!(
                r#"{{
              "schemaVersion": 1,
              "visits": [{{
                "atUtcMs": {now},
                "trigger": "reminder.water",
                "outcome": "dropped",
                "reason": "Snooze was on."
              }}]
            }}"#
            ),
        )
        .unwrap();
        let loaded = list(&dir);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].trigger, "reminder.water");
        assert_eq!(loaded[0].label, None);
    }

    #[test]
    fn visits_older_than_seven_days_are_pruned_on_write() {
        let dir = unique_dir();
        let now = 10 * Duration::days(1).num_milliseconds();
        record_at(
            &dir,
            now - Duration::days(8).num_milliseconds(),
            "random.appearance",
            VisitOutcome::Missed,
            "The Character was not on the Stage in time.",
        );
        record_at(
            &dir,
            now,
            "reminder.take_break",
            VisitOutcome::Silenced,
            "Pomodoro Work is running.",
        );
        let file: RecentVisitsFile = persist::read_json(&recent_visits_path(&dir)).unwrap();
        assert_eq!(file.visits.len(), 1);
        assert_eq!(file.visits[0].trigger, "reminder.take_break");
    }
}
