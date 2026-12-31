//! Readable text for the public `aside` command.
//!
//! A person gets this by default. It is built from the same outcome that
//! `--json` prints, so the JSON stays the contract and this text may be
//! reworded. Plain ASCII, so it reads the same on any console code page.

use chrono::{Local, TimeZone};
use serde_json::{Map, Value};

use crate::cli_help;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    color: bool,
}

impl Style {
    pub fn plain() -> Self {
        Self { color: false }
    }

    pub fn colored(color: bool) -> Self {
        Self { color }
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.color && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    pub fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }

    pub fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }

    pub fn red(&self, text: &str) -> String {
        self.paint("31", text)
    }

    pub fn green(&self, text: &str) -> String {
        self.paint("32", text)
    }

    pub fn yellow(&self, text: &str) -> String {
        self.paint("33", text)
    }

    pub fn blue(&self, text: &str) -> String {
        self.paint("34", text)
    }

    pub fn magenta(&self, text: &str) -> String {
        self.paint("35", text)
    }

    pub fn cyan(&self, text: &str) -> String {
        self.paint("36", text)
    }
}

const SHARED: &[&str] = &["ok", "command", "exitCode", "message"];

const SETTINGS: &[(&str, &str)] = &[
    ("workMinutes", "work-minutes"),
    ("breakMinutes", "break-minutes"),
    ("snoozeMinutes", "snooze-minutes"),
    ("randomEnabled", "random-enabled"),
    ("randomActiveStartMinutes", "active-start"),
    ("randomActiveEndMinutes", "active-end"),
    ("randomIntervalMinMinutes", "interval-min"),
    ("randomIntervalMaxMinutes", "interval-max"),
    ("randomDailyCap", "daily-cap"),
    ("randomCooldownMinutes", "cooldown"),
    ("waterEnabled", "water-enabled"),
    ("waterMinutes", "water-minutes"),
    ("breakEnabled", "break-enabled"),
    ("breakActiveMinutes", "break-active-minutes"),
    ("awayMinutes", "away-minutes"),
    ("displayMode", "display-mode"),
    ("displayKey", "display"),
];

struct Text<'a> {
    outcome: &'a Map<String, Value>,
    style: &'a Style,
    used: Vec<&'static str>,
    out: String,
}

pub fn render(outcome: &Value, style: &Style) -> String {
    let empty = Map::new();
    let outcome = outcome.as_object().unwrap_or(&empty);
    let mut text = Text {
        outcome,
        style,
        used: SHARED.to_vec(),
        out: String::new(),
    };
    match text.str("command") {
        "help" if text.ok() => {
            return match outcome.get("topic").and_then(Value::as_str) {
                Some(topic) => cli_help::command_page(topic, style),
                None => cli_help::main_page(style),
            };
        }
        "version" if text.ok() => return format!("aside {}\n", text.str("version")),
        _ => {}
    }
    if text.ok() {
        text.success();
    } else {
        text.failure();
    }
    text.rest();
    text.out
}

impl Text<'_> {
    fn ok(&self) -> bool {
        self.outcome.get("exitCode").and_then(Value::as_i64) == Some(0)
    }

    fn str(&self, key: &str) -> &str {
        self.outcome.get(key).and_then(Value::as_str).unwrap_or("")
    }

    fn list(&self, key: &str) -> &[Value] {
        self.outcome
            .get(key)
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn take(&mut self, keys: &[&'static str]) {
        self.used.extend_from_slice(keys);
    }

    fn line(&mut self, text: impl AsRef<str>) {
        self.out.push_str(text.as_ref());
        self.out.push('\n');
    }

    fn done(&mut self, text: &str) {
        let line = self.style.green(text);
        self.line(line);
    }

    fn pair(&mut self, key: &str, value: &str) {
        let line = format!("{}: {value}", self.style.cyan(key));
        self.line(line);
    }

    fn name(&self, text: &str) -> String {
        self.style.cyan(text)
    }

    fn success(&mut self) {
        let command = self.str("command").to_string();
        match command.as_str() {
            "appearance" | "random" | "work-complete" | "break-complete" => {
                self.take(&["visit"]);
                self.done("The Character made an appearance.");
            }
            "send-away" => self.done("The Character was sent away."),
            "import" | "reload" | "author" | "remove" => self.mutation(&command),
            "check" => {
                self.take(&["diagnostics"]);
                self.done("The Package is ready to import.");
                self.warnings();
            }
            "clips" => self.clips(),
            "pomodoro" => {
                let done = match self.str("action") {
                    "start" => "Pomodoro started.",
                    "pause" => "Pomodoro paused.",
                    _ => "Pomodoro reset.",
                };
                self.take(&["action", "timer"]);
                let line = format!("{} {}", self.style.green(done), self.timer_label());
                self.line(line);
            }
            "snooze" => {
                self.take(&["timer"]);
                let until = self
                    .outcome
                    .get("timer")
                    .and_then(|timer| timer.get("snoozeUntilUtcMs"))
                    .and_then(Value::as_i64)
                    .and_then(local_clock);
                match until {
                    Some(until) => {
                        let line = format!(
                            "{} {}",
                            self.style.green("Appearances are snoozed until"),
                            self.name(&format!("{until}."))
                        );
                        self.line(line);
                    }
                    None => self.done("Appearances are snoozed."),
                }
            }
            "resume-appearances" => {
                self.take(&["timer"]);
                self.done("Appearances are back on.");
            }
            "disable" | "enable" | "select" => self.selection(&command),
            "displays" => self.displays(),
            "settings" => self.settings(),
            "catalog" => self.catalog(),
            "recent-visits" => self.recent_visits(),
            "reminder" => self.reminder(),
            "diagnostic-log" => {
                self.take(&["path"]);
                self.done("Wrote the diagnostic log.");
                let path = self.str("path").to_string();
                self.pair("path", &path);
            }
            "skill" => {
                self.take(&["harness", "path"]);
                let line = format!(
                    "{} {}.",
                    self.style.green("Installed the aside skill for"),
                    self.name(self.str("harness"))
                );
                self.line(line);
                let path = self.str("path").to_string();
                self.pair("path", &path);
            }
            "quit" => self.done("Aside quit."),
            _ => self.done("Done."),
        }
    }

    fn mutation(&mut self, command: &str) {
        self.take(&["status", "diagnostics", "selectedId", "id"]);
        if self.str("status") == "waiting" {
            let noun = match command {
                "import" => "The Import",
                "reload" => "The Reload",
                "remove" => "The removal",
                _ => "The new Character",
            };
            self.done(&format!("{noun} finishes when the current Appearance ends."));
        } else {
            let done = match command {
                "import" => "Imported.".to_string(),
                "reload" => format!("Reloaded {}.", self.str("id")),
                "remove" => format!("Removed {}.", self.str("id")),
                _ => "Authored and imported.".to_string(),
            };
            let line = format!("{}{}", self.style.green(&done), self.selected_note());
            self.line(line);
        }
        self.warnings();
    }

    fn selection(&mut self, command: &str) {
        self.take(&["selectedId", "id"]);
        let id = self.name(self.str("id"));
        let line = match command {
            "disable" => format!("{} {id}.{}", self.style.green("Disabled"), self.selected_note()),
            "enable" => format!("{} {id}.", self.style.green("Enabled")),
            _ => format!("{id} {}", self.style.green("is selected.")),
        };
        self.line(line);
    }

    fn selected_note(&self) -> String {
        match self.outcome.get("selectedId").and_then(Value::as_str) {
            Some(id) if !id.is_empty() => format!(" {} is selected.", self.name(id)),
            _ => String::new(),
        }
    }

    fn timer_label(&self) -> String {
        self.outcome
            .get("timer")
            .and_then(|timer| timer.get("label"))
            .and_then(Value::as_str)
            .map(|label| self.style.dim(&format!("({label})")))
            .unwrap_or_default()
    }

    fn clips(&mut self) {
        self.take(&["clips"]);
        let clips: Vec<String> = self
            .list("clips")
            .iter()
            .map(|clip| clip.as_str().map(str::to_string).unwrap_or_else(|| clip.to_string()))
            .collect();
        if clips.is_empty() {
            self.done("The GLB has no Clips.");
            return;
        }
        let line = self.style.bold(&format!("{}:", count(clips.len(), "Clip")));
        self.line(line);
        for clip in clips {
            let line = format!("- {}", self.name(&clip));
            self.line(line);
        }
    }

    fn displays(&mut self) {
        self.take(&["displays"]);
        let displays = self.list("displays").to_vec();
        if displays.is_empty() {
            self.done("No connected Displays found.");
            return;
        }
        let title = self
            .style
            .bold(&format!("{}:", count(displays.len(), "Display")));
        self.line(title);
        for display in &displays {
            let index = display.get("index").and_then(Value::as_u64).unwrap_or(0);
            let label = display.get("label").and_then(Value::as_str).unwrap_or("");
            let key = display.get("key").and_then(Value::as_str).unwrap_or("");
            let line = format!("- {}  {label}", self.name(&index.to_string()));
            self.line(line);
            if !key.is_empty() {
                self.line(format!("  {}", self.style.dim(&format!("key: {key}"))));
            }
        }
    }

    fn settings(&mut self) {
        self.take(&["settings", "changed"]);
        let changed = self.str("changed").to_string();
        if !changed.is_empty() {
            let line = format!("{} {}.", self.style.green("Saved"), self.name(&changed));
            self.line(line);
            self.line("");
        }
        let Some(settings) = self.outcome.get("settings").and_then(Value::as_object) else {
            return;
        };
        let settings = settings.clone();
        for (field, key) in SETTINGS {
            let Some(value) = settings.get(*field) else {
                continue;
            };
            let shown = match (*key, value.as_u64()) {
                ("active-start" | "active-end", Some(minutes)) => format!(
                    "{:02}:{:02} {}",
                    minutes / 60,
                    minutes % 60,
                    self.style.dim(&format!("({minutes})"))
                ),
                _ => scalar(value),
            };
            let label = if *key == changed {
                self.style.bold(&self.style.cyan(key))
            } else {
                self.style.cyan(key)
            };
            self.line(format!("{label}: {shown}"));
        }
        for (field, value) in &settings {
            let known = SETTINGS.iter().any(|(name, _)| *name == field.as_str());
            if !known && field != "schemaVersion" {
                self.pair(field, &scalar(value));
            }
        }
    }

    fn reminder(&mut self) {
        self.take(&["action", "reminders", "reminder", "field"]);
        if self.outcome.get("reminders").is_some() {
            let reminders = self.list("reminders").to_vec();
            if reminders.is_empty() {
                self.done("No Personal reminders yet.");
                return;
            }
            let title = self
                .style
                .bold(&format!("{}:", count(reminders.len(), "Personal reminder")));
            self.line(title);
            for reminder in &reminders {
                self.reminder_line(reminder);
            }
            return;
        }
        if let Some(reminder) = self.outcome.get("reminder").cloned() {
            match self.str("action") {
                "on" => {
                    self.done("Turned on the Personal reminder.");
                    self.reminder_line(&reminder);
                }
                "off" => {
                    self.done("Turned off the Personal reminder.");
                    self.reminder_line(&reminder);
                }
                "remove" => {
                    let text = reminder.get("text").and_then(Value::as_str).unwrap_or("");
                    if text.is_empty() {
                        self.done("Removed the Personal reminder.");
                    } else {
                        let line = format!(
                            "{} {}.",
                            self.style.green("Removed"),
                            self.name(text)
                        );
                        self.line(line);
                    }
                }
                "edit" => {
                    self.done("Updated the Personal reminder.");
                    self.reminder_line(&reminder);
                }
                _ => {
                    self.done("Saved the Personal reminder.");
                    self.reminder_line(&reminder);
                }
            }
        }
    }

    fn reminder_line(&mut self, reminder: &Value) {
        let id = reminder.get("id").and_then(Value::as_str).unwrap_or("");
        let text = reminder.get("text").and_then(Value::as_str).unwrap_or("");
        let summary = reminder.get("summary").and_then(Value::as_str).unwrap_or("");
        let enabled = reminder
            .get("enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let state = if enabled { "on" } else { "off" };
        let line = format!(
            "- {} {} {} ({})",
            self.name(text),
            self.style.dim(summary),
            state,
            id
        );
        self.line(line);
    }

    fn recent_visits(&mut self) {
        self.take(&["visits"]);
        let visits = self.list("visits").to_vec();
        if visits.is_empty() {
            self.done("No Recent visits in the last seven days.");
            return;
        }
        let title = self
            .style
            .bold(&format!("{}:", count(visits.len(), "Recent visit")));
        self.line(title);
        for visit in &visits {
            let at = visit
                .get("atUtcMs")
                .and_then(Value::as_i64)
                .and_then(local_clock)
                .unwrap_or_else(|| visit.get("atUtcMs").map(scalar).unwrap_or_default());
            let trigger = visit.get("trigger").and_then(Value::as_str).unwrap_or("");
            let label = visit.get("label").and_then(Value::as_str).unwrap_or("");
            let kind = if label.is_empty() { trigger } else { label };
            let outcome = match visit.get("outcome").and_then(Value::as_str).unwrap_or("") {
                "presented" => "Presented",
                "missed" => "Missed",
                "dropped" => "Dropped",
                "merged" => "Merged",
                "silenced" => "Silenced",
                "replaced" => "Replaced",
                other => other,
            };
            let reason = visit.get("reason").and_then(Value::as_str).unwrap_or("");
            let line = format!(
                "- {} {} {} {}",
                self.style.dim(&at),
                self.name(kind),
                outcome,
                reason
            );
            self.line(line);
        }
    }

    fn catalog(&mut self) {
        self.take(&["action", "lines", "line"]);
        if let Some(line) = self.outcome.get("line").cloned() {
            let heading = match self.str("action") {
                "edit" => "Updated the Line catalog:",
                "remove" => "Removed from the Line catalog:",
                _ => "Added to the Line catalog:",
            };
            self.done(heading);
            self.catalog_line(&line);
            return;
        }
        let lines = self.list("lines").to_vec();
        if lines.is_empty() {
            self.done("No sentences added yet.");
            return;
        }
        let title = self.style.bold(&format!("{}:", count(lines.len(), "added sentence")));
        self.line(title);
        for line in &lines {
            self.catalog_line(line);
        }
    }

    fn catalog_line(&mut self, line: &Value) {
        let id = line.get("id").and_then(Value::as_str).unwrap_or("");
        let key = line.get("key").and_then(Value::as_str).unwrap_or("");
        let text = line.get("text").and_then(Value::as_str).unwrap_or("");
        let long_work = line.get("longWork").and_then(Value::as_bool) == Some(true);
        let tag = if long_work {
            format!(" {}", self.style.dim("(Long Work)"))
        } else {
            String::new()
        };
        let suffix = if id.is_empty() {
            String::new()
        } else {
            format!(" {}", self.style.dim(&format!("({id})")))
        };
        let line = format!("- {} {text}{tag}{suffix}", self.style.dim(&format!("[{key}]")));
        self.line(line);
    }

    fn failure(&mut self) {
        self.take(&["visit", "reason", "status", "diagnostics", "selectedId", "id", "usage", "timer"]);
        let command = self.str("command").to_string();
        let problems = self.list("diagnostics").len();
        let (headline, hint) = match (self.str("visit"), self.str("status")) {
            ("blocked", _) => (
                "Snooze is on, so the visit did not start.".to_string(),
                Some("Run aside resume-appearances to end Snooze.".to_string()),
            ),
            ("missed", _) => (
                "The Character did not reach the Stage in time. The visit was missed.".to_string(),
                None,
            ),
            (_, "needsConfirmation") => {
                let flag = if command == "author" { "--replace" } else { "--confirm" };
                (
                    "Nothing was replaced.".to_string(),
                    Some(format!("Run the command again with {flag} to replace it.")),
                )
            }
            _ if problems > 0 => {
                let what = match command.as_str() {
                    "check" => "This folder is not a usable Character Package",
                    "clips" => "The Clips could not be read",
                    "import" => "The Import failed",
                    "reload" => "The Reload failed; the installed Package is unchanged",
                    "author" => "The Character could not be authored",
                    _ => "The command failed",
                };
                (format!("{what} ({}).", count(problems, "problem")), None)
            }
            _ => (self.str("message").to_string(), None),
        };
        let line = format!("{} {headline}", self.style.red(&self.style.bold("error:")));
        self.line(line);
        if let Some(hint) = hint {
            let hint = self.style.dim(&hint);
            self.line(hint);
        }
        let label = self.timer_label();
        if !label.is_empty() {
            self.line(label);
        }
        if problems > 0 {
            self.line("");
            self.diagnostics();
        }
        let usage = self.str("usage").to_string();
        if !usage.is_empty() {
            let line = self.style.dim(&format!("Run {usage} for usage."));
            self.line(line);
        }
    }

    fn warnings(&mut self) {
        let warnings = self.list("diagnostics").len();
        if warnings == 0 {
            return;
        }
        self.line("");
        let title = self.style.yellow(&format!("{}:", count(warnings, "warning")));
        self.line(title);
        self.diagnostics();
    }

    fn diagnostics(&mut self) {
        for diagnostic in self.list("diagnostics").to_vec() {
            let field = |key: &str| {
                diagnostic
                    .get(key)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string()
            };
            let line = format!(
                "- {} {}",
                self.style.dim(&format!("[{}]", field("code"))),
                field("message")
            );
            self.line(line);
            let place = match (field("path").as_str(), field("field").as_str()) {
                ("", "") => String::new(),
                (path, "") => format!("in {path}"),
                ("", name) => format!("at {name}"),
                (path, name) => format!("in {path} at {name}"),
            };
            for detail in [field("remedy"), place] {
                if !detail.is_empty() {
                    let line = format!("  {}", self.style.dim(&detail));
                    self.line(line);
                }
            }
        }
    }

    fn rest(&mut self) {
        let extra: Vec<(String, String)> = self
            .outcome
            .iter()
            .filter(|(key, _)| !self.used.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), scalar(value)))
            .collect();
        for (key, value) in extra {
            self.pair(&key, &value);
        }
    }
}

fn scalar(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "none".into(),
        other => other.to_string(),
    }
}

fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

fn local_clock(utc_ms: i64) -> Option<String> {
    Local
        .timestamp_millis_opt(utc_ms)
        .single()
        .map(|time| time.format("%H:%M").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Outcome;
    use serde_json::json;

    fn plain(outcome: &Outcome) -> String {
        render(&outcome.value(), &Style::plain())
    }

    #[test]
    fn a_failed_check_lists_its_problems() {
        let outcome = Outcome::fail("check", "[a] b").field(
            "diagnostics",
            json!([
                { "code": "talk_clip_missing", "message": "The talk Clip is missing.", "remedy": "Pick Wave.", "path": "manifest.json", "field": "animations.talk" },
                { "code": "io_error", "message": "No folder." }
            ]),
        );
        let text = plain(&outcome);
        assert!(text.starts_with("error: This folder is not a usable Character Package (2 problems)."));
        assert!(text.contains("- [talk_clip_missing] The talk Clip is missing.\n  Pick Wave.\n  in manifest.json at animations.talk\n"));
        assert!(!text.contains("[a] b"));
    }

    #[test]
    fn a_snoozed_visit_says_why() {
        let outcome = Outcome::ok("appearance")
            .exit(1)
            .field("visit", "blocked")
            .field("reason", "snooze");
        let text = plain(&outcome);
        assert!(text.starts_with("error: Snooze is on"));
        assert!(text.contains("resume-appearances"));
    }

    #[test]
    fn recent_visits_name_the_outcome_and_the_reason() {
        let outcome = Outcome::ok("recent-visits").field(
            "visits",
            json!([{
                "atUtcMs": 1_766_000_000_000i64,
                "trigger": "reminder.water",
                "outcome": "dropped",
                "reason": "Snooze was on."
            }]),
        );
        let text = plain(&outcome);
        assert!(text.contains("1 Recent visit:"));
        assert!(text.contains("reminder.water"));
        assert!(text.contains("Dropped"));
        assert!(text.contains("Snooze was on."));
    }

    #[test]
    fn settings_read_as_keys_and_clock_times() {
        let outcome = Outcome::ok("settings")
            .field("changed", "work-minutes")
            .field(
                "settings",
                json!({ "schemaVersion": 1, "workMinutes": 50, "randomEnabled": true, "randomActiveStartMinutes": 540 }),
            );
        let text = plain(&outcome);
        assert!(text.starts_with("Saved work-minutes.\n\n"));
        assert!(text.contains("work-minutes: 50\n"));
        assert!(text.contains("random-enabled: true\n"));
        assert!(text.contains("active-start: 09:00 (540)\n"));
        assert!(!text.contains("schemaVersion"));
    }

    #[test]
    fn a_usage_error_points_to_help() {
        let outcome = Outcome::usage("author needs --glb.").field("usage", "aside author --help");
        assert_eq!(
            plain(&outcome),
            "error: author needs --glb.\nRun aside author --help for usage.\n"
        );
    }

    #[test]
    fn unknown_fields_are_still_shown() {
        let outcome = Outcome::ok("quit").field("note", "later");
        assert_eq!(plain(&outcome), "Aside quit.\nnote: later\n");
    }

    #[test]
    fn color_wraps_the_error_prefix() {
        let outcome = Outcome::fail("quit", "No.");
        let text = render(&outcome.value(), &Style::colored(true));
        assert!(text.contains("\x1b[31m\x1b[1merror:\x1b[0m\x1b[0m"));
    }

    #[test]
    fn reminder_actions_report_on_off_and_remove() {
        let sample = json!({
            "id": "r1",
            "text": "Call mom",
            "summary": "Daily at 6:00 PM",
            "enabled": true
        });
        let on = plain(&Outcome::ok("reminder").field("action", "on").field("reminder", sample.clone()));
        assert!(on.starts_with("Turned on the Personal reminder.\n- Call mom"));
        let off = plain(&Outcome::ok("reminder").field("action", "off").field("reminder", json!({
            "id": "r1",
            "text": "Call mom",
            "summary": "Daily at 6:00 PM",
            "enabled": false
        })));
        assert!(off.starts_with("Turned off the Personal reminder.\n- Call mom"));
        let removed = plain(&Outcome::ok("reminder").field("action", "remove").field("reminder", sample));
        assert_eq!(removed, "Removed Call mom.\n");
    }
}
