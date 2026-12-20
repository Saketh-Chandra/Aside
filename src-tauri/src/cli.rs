//! The public `aside` command.
//!
//! Arguments are parsed here into one outcome and an exit code. A person gets
//! the outcome as text; `--json` prints it as one JSON object for a harness.
//! `check` and `clips` use the same Package validator as Import and do not
//! need the running app. Debug visit names stay out of release builds.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::{
    character::{self, validation_context, Diagnostic, ValidationContext},
    cli_help::{self, VERSION},
    cli_text::Style,
    persist::character_state_path,
};

const COMMAND_LIMIT: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Launch,
    Help(Option<String>),
    Version,
    Run(Command),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    pub message: String,
    pub topic: Option<String>,
}

impl UsageError {
    pub fn outcome(&self) -> Outcome {
        let usage = match &self.topic {
            Some(topic) => format!("aside {topic} --help"),
            None => "aside help".into(),
        };
        Outcome::usage(&self.message).field("usage", usage)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub json: bool,
    pub request: Result<Request, UsageError>,
}

/// `--json`, `--help`, and `--version` count anywhere on the line, so a
/// sentence or path cannot be one of those words.
pub fn parse_invocation(args: &[String]) -> Invocation {
    let mut json = false;
    let mut help = false;
    let mut version = false;
    let mut rest = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            "--help" | "-h" => help = true,
            "--version" => version = true,
            _ => rest.push(arg.clone()),
        }
    }
    let request = if version {
        Ok(Request::Version)
    } else if help || rest.first().map(String::as_str) == Some("help") {
        let topic = if help { rest.first() } else { rest.get(1) };
        match topic {
            None => Ok(Request::Help(None)),
            Some(topic) if cli_help::has_page(topic) => Ok(Request::Help(Some(topic.clone()))),
            Some(topic) => Err(UsageError {
                message: format!("Unknown command \"{topic}\"."),
                topic: None,
            }),
        }
    } else {
        match parse_args(&rest) {
            Ok(Some(command)) => Ok(Request::Run(command)),
            Ok(None) => Ok(Request::Launch),
            Err(message) => Err(UsageError {
                message,
                topic: rest.first().filter(|verb| cli_help::has_page(verb)).cloned(),
            }),
        }
    };
    Invocation { json, request }
}

pub fn help_outcome(topic: Option<&str>) -> Outcome {
    let plain = Style::plain();
    match topic {
        Some(topic) => Outcome::ok("help")
            .field("topic", topic)
            .field("message", cli_help::command_page(topic, &plain)),
        None => Outcome::ok("help").field("message", cli_help::main_page(&plain)),
    }
}

pub fn version_outcome() -> Outcome {
    Outcome::ok("version").field("version", VERSION)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorArgs {
    pub glb: PathBuf,
    pub name: String,
    pub visit: String,
    pub idle: String,
    pub talk: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrance: Option<String>,
    pub talk_plays: u32,
    pub entrance_plays: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_plays: Option<u32>,
    pub replace: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderCliInput {
    pub text: String,
    pub hour: u32,
    pub minute: u32,
    pub repeat: crate::personal::Repeat,
    pub show_during_work: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroAction {
    Start,
    Pause,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harness {
    Cursor,
    Claude,
    Codex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Appearance,
    SendAway,
    Import(PathBuf),
    Check(PathBuf),
    Quit,
    Pomodoro(PomodoroAction),
    Snooze,
    ResumeAppearances,
    Reload {
        id: String,
        folder: PathBuf,
        confirm: bool,
    },
    Remove(String),
    Disable(String),
    Enable(String),
    Select(String),
    Author(AuthorArgs),
    Clips(PathBuf),
    SettingsGet,
    SettingsSet {
        key: String,
        value: String,
    },
    CatalogList,
    CatalogAdd {
        key: String,
        text: String,
        long_work: bool,
    },
    RecentVisits,
    ReminderList,
    ReminderAdd(ReminderCliInput),
    ReminderEdit {
        id: String,
        input: ReminderCliInput,
    },
    ReminderOn(String),
    ReminderOff(String),
    ReminderRemove(String),
    DiagnosticLog,
    SkillInstall(Harness),
    Help,
    #[cfg(any(debug_assertions, test))]
    Random,
    #[cfg(any(debug_assertions, test))]
    WorkComplete,
    #[cfg(any(debug_assertions, test))]
    BreakComplete,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub ok: bool,
    pub command: String,
    pub exit_code: i32,
    fields: Map<String, Value>,
}

impl Outcome {
    pub fn ok(command: impl Into<String>) -> Self {
        Self {
            ok: true,
            command: command.into(),
            exit_code: 0,
            fields: Map::new(),
        }
    }

    pub fn fail(command: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ok(command).exit(1).field("message", message.into())
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Self::fail("aside", message).exit(2)
    }

    pub fn exit(mut self, code: i32) -> Self {
        self.exit_code = code;
        self.ok = code == 0;
        self
    }

    pub fn field(mut self, key: &str, value: impl Serialize) -> Self {
        self.fields.insert(
            key.to_string(),
            serde_json::to_value(value).unwrap_or(Value::Null),
        );
        self
    }

    pub fn value(&self) -> Value {
        let mut map = Map::new();
        map.insert("ok".to_string(), json!(self.ok));
        map.insert("command".to_string(), json!(self.command));
        map.insert("exitCode".to_string(), json!(self.exit_code));
        for (key, value) in &self.fields {
            map.insert(key.clone(), value.clone());
        }
        Value::Object(map)
    }

    pub fn json(&self) -> String {
        self.value().to_string()
    }
}

pub fn command_name(command: &Command) -> &'static str {
    match command {
        Command::Appearance => "appearance",
        Command::SendAway => "send-away",
        Command::Import(_) => "import",
        Command::Check(_) => "check",
        Command::Quit => "quit",
        Command::Pomodoro(_) => "pomodoro",
        Command::Snooze => "snooze",
        Command::ResumeAppearances => "resume-appearances",
        Command::Reload { .. } => "reload",
        Command::Remove(_) => "remove",
        Command::Disable(_) => "disable",
        Command::Enable(_) => "enable",
        Command::Select(_) => "select",
        Command::Author(_) => "author",
        Command::Clips(_) => "clips",
        Command::SettingsGet | Command::SettingsSet { .. } => "settings",
        Command::CatalogList | Command::CatalogAdd { .. } => "catalog",
        Command::RecentVisits => "recent-visits",
        Command::ReminderList
        | Command::ReminderAdd(_)
        | Command::ReminderEdit { .. }
        | Command::ReminderOn(_)
        | Command::ReminderOff(_)
        | Command::ReminderRemove(_) => "reminder",
        Command::DiagnosticLog => "diagnostic-log",
        Command::SkillInstall(_) => "skill",
        Command::Help => "help",
        #[cfg(any(debug_assertions, test))]
        Command::Random => "random",
        #[cfg(any(debug_assertions, test))]
        Command::WorkComplete => "work-complete",
        #[cfg(any(debug_assertions, test))]
        Command::BreakComplete => "break-complete",
    }
}

pub fn needs_app(command: &Command) -> bool {
    !matches!(
        command,
        Command::Check(_) | Command::Clips(_) | Command::SkillInstall(_) | Command::Help
    )
}

pub fn parse_args(args: &[String]) -> Result<Option<Command>, String> {
    let Some(verb) = args.first() else {
        return Ok(None);
    };
    let command = match verb.as_str() {
        "appearance" => bare(args, Command::Appearance)?,
        "send-away" => bare(args, Command::SendAway)?,
        "quit" => bare(args, Command::Quit)?,
        "snooze" => bare(args, Command::Snooze)?,
        "resume-appearances" => bare(args, Command::ResumeAppearances)?,
        "diagnostic-log" => bare(args, Command::DiagnosticLog)?,
        "recent-visits" => bare(args, Command::RecentVisits)?,
        "reminder" => parse_reminder(&args[1..])?,
        "help" => bare(args, Command::Help)?,
        "import" => Command::Import(require_path(&args[1..], "import needs a folder.")?),
        "check" => Command::Check(require_path(&args[1..], "check needs a folder.")?),
        "clips" => Command::Clips(require_path(&args[1..], "clips needs a GLB file.")?),
        "pomodoro" => parse_pomodoro(&args[1..])?,
        "reload" => parse_reload(&args[1..])?,
        "remove" => Command::Remove(require_id(&args[1..], "remove")?),
        "disable" => Command::Disable(require_id(&args[1..], "disable")?),
        "enable" => Command::Enable(require_id(&args[1..], "enable")?),
        "select" => Command::Select(require_id(&args[1..], "select")?),
        "author" => Command::Author(parse_author(&args[1..])?),
        "settings" => parse_settings(&args[1..])?,
        "catalog" => parse_catalog(&args[1..])?,
        "skill" => parse_skill(&args[1..])?,
        #[cfg(any(debug_assertions, test))]
        "random" if cfg!(debug_assertions) => bare(args, Command::Random)?,
        #[cfg(any(debug_assertions, test))]
        "work-complete" if cfg!(debug_assertions) => bare(args, Command::WorkComplete)?,
        #[cfg(any(debug_assertions, test))]
        "break-complete" if cfg!(debug_assertions) => bare(args, Command::BreakComplete)?,
        other => {
            return Err(format!("Unknown command \"{other}\"."));
        }
    };
    Ok(Some(command))
}

pub fn encode_line(command: &Command) -> Result<String, String> {
    if encode_body(command).len() > COMMAND_LIMIT {
        return Err("command is too long".into());
    }
    Ok(format!("{}\n", encode_body(command)))
}

pub fn decode_line(line: &str) -> Result<Command, String> {
    if line.len() > COMMAND_LIMIT {
        return Err("command is too long".into());
    }
    if let Some(path) = line.strip_prefix("import\t") {
        return path_command(path, "import", Command::Import);
    }
    if let Some(path) = line.strip_prefix("check\t") {
        return path_command(path, "check", Command::Check);
    }
    if let Some(path) = line.strip_prefix("clips\t") {
        return path_command(path, "clips", Command::Clips);
    }
    if let Some(rest) = line.strip_prefix("reload\t") {
        let mut parts = rest.splitn(3, '\t');
        let id = parts.next().unwrap_or("");
        let confirm = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("");
        if id.is_empty() || path.is_empty() || (confirm != "0" && confirm != "1") {
            return Err("reload needs an id and a folder.".into());
        }
        let folder = PathBuf::from(path);
        reject_reserved_path_chars(&folder)?;
        return Ok(Command::Reload {
            id: id.to_string(),
            folder,
            confirm: confirm == "1",
        });
    }
    if let Some(id) = line.strip_prefix("remove\t") {
        return Ok(Command::Remove(require_token(id, "remove")?));
    }
    if let Some(id) = line.strip_prefix("disable\t") {
        return Ok(Command::Disable(require_token(id, "disable")?));
    }
    if let Some(id) = line.strip_prefix("enable\t") {
        return Ok(Command::Enable(require_token(id, "enable")?));
    }
    if let Some(id) = line.strip_prefix("select\t") {
        return Ok(Command::Select(require_token(id, "select")?));
    }
    if let Some(json_body) = line.strip_prefix("author\t") {
        let args: AuthorArgs = serde_json::from_str(json_body)
            .map_err(|_| "author needs a GLB, a name, a visit, an idle Clip, and a talk Clip.")?;
        reject_reserved_path_chars(&args.glb)?;
        return Ok(Command::Author(args));
    }
    if let Some(rest) = line.strip_prefix("settings\t") {
        let mut parts = rest.splitn(2, '\t');
        let key = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        if key.is_empty() {
            return Err("settings set needs a key and a value.".into());
        }
        return Ok(Command::SettingsSet {
            key: key.to_string(),
            value: value.to_string(),
        });
    }
    if let Some(rest) = line.strip_prefix("catalog\t") {
        let mut parts = rest.splitn(3, '\t');
        let key = parts.next().unwrap_or("");
        let long_work = parts.next().unwrap_or("");
        let text = parts.next().unwrap_or("");
        if key.is_empty() || text.is_empty() || (long_work != "0" && long_work != "1") {
            return Err("catalog add needs a Trigger key and a sentence.".into());
        }
        return Ok(Command::CatalogAdd {
            key: key.to_string(),
            text: text.to_string(),
            long_work: long_work == "1",
        });
    }
    if let Some(action) = line.strip_prefix("pomodoro\t") {
        return Ok(Command::Pomodoro(parse_pomodoro_action(action)?));
    }
    if let Some(name) = line.strip_prefix("skill\t") {
        return Ok(Command::SkillInstall(parse_harness(name)?));
    }
    match line {
        "appearance" => Ok(Command::Appearance),
        "send-away" => Ok(Command::SendAway),
        "quit" => Ok(Command::Quit),
        "snooze" => Ok(Command::Snooze),
        "resume-appearances" => Ok(Command::ResumeAppearances),
        "diagnostic-log" => Ok(Command::DiagnosticLog),
        "recent-visits" => Ok(Command::RecentVisits),
        "settings" => Ok(Command::SettingsGet),
        other if other == "reminder\tlist" => Ok(Command::ReminderList),
        other if other.starts_with("reminder\t") => decode_reminder(other),
        "catalog" => Ok(Command::CatalogList),
        "help" => Ok(Command::Help),
        #[cfg(any(debug_assertions, test))]
        "random" if cfg!(debug_assertions) => Ok(Command::Random),
        #[cfg(any(debug_assertions, test))]
        "work-complete" if cfg!(debug_assertions) => Ok(Command::WorkComplete),
        #[cfg(any(debug_assertions, test))]
        "break-complete" if cfg!(debug_assertions) => Ok(Command::BreakComplete),
        other => Err(format!("Unknown command \"{other}\".")),
    }
}

pub fn perform_offline(command: &Command) -> Outcome {
    match command {
        Command::Check(folder) => check_folder(folder),
        Command::Clips(path) => list_clips(path),
        Command::SkillInstall(harness) => install_skill(*harness),
        Command::Help => help_outcome(None),
        _ => Outcome::fail(
            command_name(command),
            "Aside has to be running for that command.",
        ),
    }
}

pub fn check_folder(folder: &Path) -> Outcome {
    check_with(folder, &installed_context())
}

fn check_with(folder: &Path, context: &ValidationContext) -> Outcome {
    match character::validate::validate_package(folder, context) {
        Ok(package) => Outcome::ok("check").field("diagnostics", package.warnings),
        Err(diagnostics) => Outcome::fail("check", diagnostics_message(&diagnostics))
            .field("diagnostics", diagnostics),
    }
}

fn list_clips(path: &Path) -> Outcome {
    match character::read_glb_clips(path) {
        Ok(clips) => Outcome::ok("clips").field("clips", clips),
        Err(diagnostics) => Outcome::fail("clips", diagnostics_message(&diagnostics))
            .field("diagnostics", diagnostics),
    }
}

fn install_skill(harness: Harness) -> Outcome {
    let Some(home) = home_dir() else {
        return Outcome::fail("skill", "The home directory is not available.");
    };
    let dir = harness_dir(&home, harness);
    if let Err(error) = fs::create_dir_all(&dir) {
        return Outcome::fail("skill", error.to_string());
    }
    let path = dir.join("SKILL.md");
    if let Err(error) = fs::write(&path, include_str!("../resources/aside-skill/SKILL.md")) {
        return Outcome::fail("skill", error.to_string());
    }
    let path = path.to_string_lossy().to_string();
    Outcome::ok("skill")
        .field("harness", harness_name(harness))
        .field("path", path)
}

pub fn diagnostics_message(diagnostics: &[Diagnostic]) -> String {
    if diagnostics.is_empty() {
        return "The Character Package could not be used.".into();
    }
    diagnostics
        .iter()
        .map(|diagnostic| {
            let remedy = diagnostic
                .remedy
                .as_deref()
                .map(|remedy| format!(" {remedy}"))
                .unwrap_or_default();
            format!("[{}] {}{}", diagnostic.code, diagnostic.message, remedy)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn encode_body(command: &Command) -> String {
    match command {
        Command::Appearance => "appearance".into(),
        Command::SendAway => "send-away".into(),
        Command::Quit => "quit".into(),
        Command::Snooze => "snooze".into(),
        Command::ResumeAppearances => "resume-appearances".into(),
        Command::DiagnosticLog => "diagnostic-log".into(),
        Command::RecentVisits => "recent-visits".into(),
        Command::ReminderList => "reminder\tlist".into(),
        Command::ReminderAdd(input) => format!(
            "reminder\tadd\t{}",
            serde_json::to_string(input).unwrap_or_else(|_| "{}".into())
        ),
        Command::ReminderEdit { id, input } => format!(
            "reminder\tedit\t{id}\t{}",
            serde_json::to_string(input).unwrap_or_else(|_| "{}".into())
        ),
        Command::ReminderOn(id) => format!("reminder\ton\t{id}"),
        Command::ReminderOff(id) => format!("reminder\toff\t{id}"),
        Command::ReminderRemove(id) => format!("reminder\tremove\t{id}"),
        Command::Help => "help".into(),
        Command::SettingsGet => "settings".into(),
        Command::CatalogList => "catalog".into(),
        Command::Import(path) => format!("import\t{}", path.display()),
        Command::Check(path) => format!("check\t{}", path.display()),
        Command::Clips(path) => format!("clips\t{}", path.display()),
        Command::Pomodoro(action) => format!("pomodoro\t{}", pomodoro_name(*action)),
        Command::Reload {
            id,
            folder,
            confirm,
        } => {
            format!(
                "reload\t{id}\t{}\t{}",
                if *confirm { "1" } else { "0" },
                folder.display()
            )
        }
        Command::Remove(id) => format!("remove\t{id}"),
        Command::Disable(id) => format!("disable\t{id}"),
        Command::Enable(id) => format!("enable\t{id}"),
        Command::Select(id) => format!("select\t{id}"),
        Command::Author(args) => format!(
            "author\t{}",
            serde_json::to_string(args).unwrap_or_else(|_| "{}".into())
        ),
        Command::SettingsSet { key, value } => format!("settings\t{key}\t{value}"),
        Command::CatalogAdd {
            key,
            text,
            long_work,
        } => format!(
            "catalog\t{key}\t{}\t{text}",
            if *long_work { "1" } else { "0" }
        ),
        Command::SkillInstall(harness) => format!("skill\t{}", harness_name(*harness)),
        #[cfg(any(debug_assertions, test))]
        Command::Random => "random".into(),
        #[cfg(any(debug_assertions, test))]
        Command::WorkComplete => "work-complete".into(),
        #[cfg(any(debug_assertions, test))]
        Command::BreakComplete => "break-complete".into(),
    }
}

fn bare(args: &[String], command: Command) -> Result<Command, String> {
    if args.len() > 1 {
        Err(format!("Unexpected argument \"{}\".", args[1]))
    } else {
        Ok(command)
    }
}

fn require_path(args: &[String], missing: &str) -> Result<PathBuf, String> {
    if args.is_empty() {
        return Err(missing.to_string());
    }
    let path = absolute_path(&args.join(" "));
    reject_reserved_path_chars(&path)?;
    Ok(path)
}

fn require_id(args: &[String], verb: &str) -> Result<String, String> {
    if args.len() != 1 || args[0].is_empty() {
        return Err(format!("{verb} needs a Package ID."));
    }
    if args[0].contains(['\t', '\n', '\r']) {
        return Err("The Package ID cannot contain tabs or newlines.".into());
    }
    Ok(args[0].clone())
}

fn require_token(token: &str, verb: &str) -> Result<String, String> {
    if token.is_empty() || token.contains(['\t', '\n', '\r']) {
        Err(format!("{verb} needs a Package ID."))
    } else {
        Ok(token.to_string())
    }
}

fn parse_pomodoro(args: &[String]) -> Result<Command, String> {
    let Some(action) = args.first() else {
        return Err("pomodoro needs start, pause, or reset.".into());
    };
    if args.len() > 1 {
        return Err(format!("Unexpected argument \"{}\".", args[1]));
    }
    Ok(Command::Pomodoro(parse_pomodoro_action(action)?))
}

fn parse_pomodoro_action(action: &str) -> Result<PomodoroAction, String> {
    match action {
        "start" => Ok(PomodoroAction::Start),
        "pause" => Ok(PomodoroAction::Pause),
        "reset" => Ok(PomodoroAction::Reset),
        _ => Err(format!(
            "Unknown pomodoro action \"{action}\". Use start, pause, or reset."
        )),
    }
}

fn pomodoro_name(action: PomodoroAction) -> &'static str {
    match action {
        PomodoroAction::Start => "start",
        PomodoroAction::Pause => "pause",
        PomodoroAction::Reset => "reset",
    }
}

fn parse_reload(args: &[String]) -> Result<Command, String> {
    let (confirm, rest) = take_flag(args, "--confirm");
    if rest.is_empty() {
        return Err("reload needs a Package ID and a folder.".into());
    }
    let id = rest[0].clone();
    if id.is_empty() || id.starts_with("--") {
        return Err("reload needs a Package ID and a folder.".into());
    }
    if rest.len() == 1 {
        return Err("reload needs a folder.".into());
    }
    let folder = absolute_path(&rest[1..].join(" "));
    reject_reserved_path_chars(&folder)?;
    Ok(Command::Reload {
        id,
        folder,
        confirm,
    })
}

fn parse_settings(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Ok(Command::SettingsGet);
    }
    if args[0] != "set" {
        return Err(format!("Unknown settings command \"{}\".", args[0]));
    }
    if args.len() != 3 {
        return Err("settings set needs a key and a value.".into());
    }
    if args[2].contains(['\t', '\n', '\r']) {
        return Err("The setting value cannot contain tabs or newlines.".into());
    }
    Ok(Command::SettingsSet {
        key: args[1].clone(),
        value: args[2].clone(),
    })
}

fn parse_reminder(args: &[String]) -> Result<Command, String> {
    let Some(action) = args.first().map(String::as_str) else {
        return Err("reminder needs list, add, edit, on, off, or remove.".into());
    };
    match action {
        "list" => {
            if args.len() > 1 {
                return Err(format!("Unexpected argument \"{}\".", args[1]));
            }
            Ok(Command::ReminderList)
        }
        "add" => Ok(Command::ReminderAdd(parse_reminder_input(&args[1..], "add")?)),
        "edit" => {
            if args.len() < 2 || args[1].is_empty() || args[1].starts_with("--") {
                return Err("reminder edit needs an id.".into());
            }
            Ok(Command::ReminderEdit {
                id: args[1].clone(),
                input: parse_reminder_input(&args[2..], "edit")?,
            })
        }
        "on" | "off" | "remove" => {
            if args.len() != 2 || args[1].is_empty() {
                return Err(format!("reminder {action} needs an id."));
            }
            if args[1].contains(['\t', '\n', '\r']) {
                return Err("The reminder id cannot contain tabs or newlines.".into());
            }
            match action {
                "on" => Ok(Command::ReminderOn(args[1].clone())),
                "off" => Ok(Command::ReminderOff(args[1].clone())),
                _ => Ok(Command::ReminderRemove(args[1].clone())),
            }
        }
        other => Err(format!("Unknown reminder command \"{other}\".")),
    }
}

fn parse_reminder_input(args: &[String], verb: &str) -> Result<ReminderCliInput, String> {
    let mut at = None;
    let mut once = None;
    let mut daily = false;
    let mut weekdays = false;
    let mut weekly = None;
    let mut no_work = false;
    let mut text_parts = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--at" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("reminder needs --at HH:MM.".into());
                };
                at = Some(parse_hhmm(value)?);
            }
            "--once" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("reminder needs --once YYYY-MM-DD.".into());
                };
                once = Some(value.clone());
            }
            "--daily" => daily = true,
            "--weekdays" => weekdays = true,
            "--weekly" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("reminder needs --weekly with days such as mon,wed.".into());
                };
                weekly = Some(value.clone());
            }
            "--no-work" => no_work = true,
            flag if flag.starts_with("--") => {
                return Err(format!("Unknown argument \"{flag}\"."));
            }
            part => text_parts.push(part.to_string()),
        }
        index += 1;
    }
    let text = text_parts.join(" ");
    if text.trim().is_empty() {
        return Err(format!("reminder {verb} needs the reminder text."));
    }
    if text.contains(['\t', '\n', '\r']) {
        return Err("The reminder text cannot contain tabs or newlines.".into());
    }
    let Some((hour, minute)) = at else {
        return Err("reminder needs --at HH:MM.".into());
    };
    let chosen = [once.is_some(), daily, weekdays, weekly.is_some()]
        .into_iter()
        .filter(|present| *present)
        .count();
    if chosen != 1 {
        return Err("reminder needs one of --once, --daily, --weekdays, or --weekly.".into());
    }
    let repeat = if let Some(date) = once {
        crate::personal::Repeat {
            kind: crate::personal::RepeatKind::Once,
            date: Some(date),
            days: Vec::new(),
        }
    } else if daily {
        crate::personal::Repeat {
            kind: crate::personal::RepeatKind::Daily,
            date: None,
            days: Vec::new(),
        }
    } else if weekdays {
        crate::personal::Repeat {
            kind: crate::personal::RepeatKind::Weekdays,
            date: None,
            days: Vec::new(),
        }
    } else {
        let days = weekly
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|day| !day.is_empty())
            .map(str::to_string)
            .collect();
        crate::personal::Repeat {
            kind: crate::personal::RepeatKind::Weekly,
            date: None,
            days,
        }
    };
    Ok(ReminderCliInput {
        text,
        hour,
        minute,
        repeat,
        show_during_work: !no_work,
    })
}

fn parse_hhmm(value: &str) -> Result<(u32, u32), String> {
    let Some((hour, minute)) = value.split_once(':') else {
        return Err("reminder needs --at HH:MM.".into());
    };
    let hour = hour
        .parse::<u32>()
        .map_err(|_| "reminder needs --at HH:MM.".to_string())?;
    let minute = minute
        .parse::<u32>()
        .map_err(|_| "reminder needs --at HH:MM.".to_string())?;
    if hour > 23 || minute > 59 {
        return Err("reminder needs --at HH:MM.".into());
    }
    Ok((hour, minute))
}

fn decode_reminder(line: &str) -> Result<Command, String> {
    let rest = line.strip_prefix("reminder\t").unwrap_or("");
    if rest == "list" {
        return Ok(Command::ReminderList);
    }
    if let Some(json_body) = rest.strip_prefix("add\t") {
        let input: ReminderCliInput = serde_json::from_str(json_body)
            .map_err(|_| "reminder add needs the reminder text, a time, and a repeat.")?;
        return Ok(Command::ReminderAdd(input));
    }
    if let Some(edit) = rest.strip_prefix("edit\t") {
        let mut parts = edit.splitn(2, '\t');
        let id = parts.next().unwrap_or("");
        let json_body = parts.next().unwrap_or("");
        if id.is_empty() || json_body.is_empty() {
            return Err("reminder edit needs an id.".into());
        }
        let input: ReminderCliInput = serde_json::from_str(json_body)
            .map_err(|_| "reminder edit needs the reminder text, a time, and a repeat.")?;
        return Ok(Command::ReminderEdit {
            id: id.to_string(),
            input,
        });
    }
    if let Some(id) = rest.strip_prefix("on\t") {
        return Ok(Command::ReminderOn(require_token(id, "reminder on")?));
    }
    if let Some(id) = rest.strip_prefix("off\t") {
        return Ok(Command::ReminderOff(require_token(id, "reminder off")?));
    }
    if let Some(id) = rest.strip_prefix("remove\t") {
        return Ok(Command::ReminderRemove(require_token(id, "reminder remove")?));
    }
    Err("reminder needs list, add, edit, on, off, or remove.".into())
}

fn parse_catalog(args: &[String]) -> Result<Command, String> {
    if args.first().map(String::as_str) == Some("list") && args.len() == 1 {
        return Ok(Command::CatalogList);
    }
    if args.first().map(String::as_str) != Some("add") {
        return Err("catalog needs list or add.".into());
    }
    let (long_work, rest) = take_flag(&args[1..], "--long-work");
    if rest.is_empty() {
        return Err("catalog add needs a Trigger key and a sentence.".into());
    }
    if rest.len() == 1 {
        return Err("catalog add needs a sentence.".into());
    }
    let text = rest[1..].join(" ");
    if text.contains(['\t', '\n', '\r']) || rest[0].contains(['\t', '\n', '\r']) {
        return Err("The sentence cannot contain tabs or newlines.".into());
    }
    Ok(Command::CatalogAdd {
        key: rest[0].clone(),
        text,
        long_work,
    })
}

fn parse_skill(args: &[String]) -> Result<Command, String> {
    if args.first().map(String::as_str) != Some("install") || args.len() != 2 {
        return Err("skill install needs cursor, claude, or codex.".into());
    }
    Ok(Command::SkillInstall(parse_harness(&args[1])?))
}

fn parse_harness(name: &str) -> Result<Harness, String> {
    match name {
        "cursor" => Ok(Harness::Cursor),
        "claude" => Ok(Harness::Claude),
        "codex" => Ok(Harness::Codex),
        other => Err(format!(
            "Unknown harness \"{other}\". Use cursor, claude, or codex."
        )),
    }
}

fn harness_name(harness: Harness) -> &'static str {
    match harness {
        Harness::Cursor => "cursor",
        Harness::Claude => "claude",
        Harness::Codex => "codex",
    }
}

fn parse_author(args: &[String]) -> Result<AuthorArgs, String> {
    let mut glb = None;
    let mut name = None;
    let mut visit = None;
    let mut idle = None;
    let mut talk = None;
    let mut entrance = None;
    let mut talk_plays = 1u32;
    let mut entrance_plays = 1u32;
    let mut idle_plays = None;
    let mut replace = false;
    let mut index = 0;
    while index < args.len() {
        let flag = args[index].as_str();
        if flag == "--replace" {
            replace = true;
            index += 1;
            continue;
        }
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("Missing value for {flag}."))?;
        match flag {
            "--glb" => glb = Some(absolute_path(value)),
            "--name" => name = Some(value.clone()),
            "--visit" => visit = Some(value.clone()),
            "--idle" => idle = Some(value.clone()),
            "--talk" => talk = Some(value.clone()),
            "--entrance" => entrance = Some(value.clone()),
            "--talk-plays" => talk_plays = parse_play_count(value)?,
            "--entrance-plays" => entrance_plays = parse_play_count(value)?,
            "--idle-plays" => idle_plays = Some(parse_play_count(value)?),
            other => return Err(format!("Unknown option \"{other}\".")),
        }
        index += 2;
    }
    let glb = glb.ok_or("author needs --glb.")?;
    reject_reserved_path_chars(&glb)?;
    let name = name.ok_or("author needs --name.")?;
    let visit = visit.ok_or("author needs --visit.")?;
    let idle = idle.ok_or("author needs --idle.")?;
    let talk = talk.ok_or("author needs --talk.")?;
    Ok(AuthorArgs {
        glb,
        name,
        visit,
        idle,
        talk,
        entrance,
        talk_plays,
        entrance_plays,
        idle_plays,
        replace,
    })
}

fn parse_play_count(value: &str) -> Result<u32, String> {
    let count = value.parse::<u32>().map_err(|_| {
        "A Play count is a whole number of at least 1. Zero is not a count.".to_string()
    })?;
    if count >= 1 {
        Ok(count)
    } else {
        Err("A Play count is a whole number of at least 1. Zero is not a count.".into())
    }
}

fn take_flag(args: &[String], flag: &str) -> (bool, Vec<String>) {
    let mut present = false;
    let mut rest = Vec::new();
    for arg in args {
        if arg == flag {
            present = true;
        } else {
            rest.push(arg.clone());
        }
    }
    (present, rest)
}

fn path_command(
    path: &str,
    verb: &str,
    build: impl FnOnce(PathBuf) -> Command,
) -> Result<Command, String> {
    if path.is_empty() {
        return Err(format!("{verb} needs a path."));
    }
    let path = PathBuf::from(path);
    reject_reserved_path_chars(&path)?;
    Ok(build(path))
}

fn absolute_path(path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

fn reject_reserved_path_chars(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy();
    if text.contains(['\n', '\r', '\t']) {
        Err("The path cannot contain tabs or newlines.".into())
    } else if path.to_str().is_none() {
        Err("The path must be Unicode.".into())
    } else {
        Ok(())
    }
}

fn installed_context() -> ValidationContext {
    let Some(data_dir) = app_data_dir().filter(|path| path.is_dir()) else {
        return reserved_context();
    };
    let state = character::load_state(&character_state_path(&data_dir));
    let inventory = character::scan_inventory(&data_dir, &state, None, cfg!(debug_assertions));
    validation_context(&inventory)
}

fn reserved_context() -> ValidationContext {
    let reserved = character::reserved_ids();
    ValidationContext {
        occupied_ids: reserved.clone(),
        reserved_ids: reserved,
        ..ValidationContext::default()
    }
}

pub(crate) fn app_data_dir() -> Option<PathBuf> {
    let base = app_data_base()?;
    Some(base.join("com.saketh-chandra.aside"))
}

fn app_data_base() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("APPDATA").map(PathBuf::from)
    }
    #[cfg(target_os = "macos")]
    {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
    }
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("USERPROFILE").map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        env::var_os("HOME").map(PathBuf::from)
    }
}

fn harness_dir(home: &Path, harness: Harness) -> PathBuf {
    let root = match harness {
        Harness::Cursor => home.join(".cursor"),
        Harness::Claude => home.join(".claude"),
        Harness::Codex => home.join(".codex"),
    };
    root.join("skills").join("aside")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_public_commands() {
        assert_eq!(parse_args(&[]).unwrap(), None);
        assert_eq!(
            parse_args(&["appearance".into()]).unwrap(),
            Some(Command::Appearance)
        );
        assert_eq!(
            parse_args(&["send-away".into()]).unwrap(),
            Some(Command::SendAway)
        );
        assert_eq!(parse_args(&["quit".into()]).unwrap(), Some(Command::Quit));
        assert_eq!(
            parse_args(&["pomodoro".into(), "start".into()]).unwrap(),
            Some(Command::Pomodoro(PomodoroAction::Start))
        );
        assert_eq!(
            parse_args(&["snooze".into()]).unwrap(),
            Some(Command::Snooze)
        );
        assert_eq!(
            parse_args(&["recent-visits".into()]).unwrap(),
            Some(Command::RecentVisits)
        );
        assert_eq!(
            parse_args(&[
                "reminder".into(),
                "add".into(),
                "Call mom".into(),
                "--at".into(),
                "18:00".into(),
                "--weekly".into(),
                "sun".into(),
            ])
            .unwrap(),
            Some(Command::ReminderAdd(ReminderCliInput {
                text: "Call mom".into(),
                hour: 18,
                minute: 0,
                repeat: crate::personal::Repeat {
                    kind: crate::personal::RepeatKind::Weekly,
                    date: None,
                    days: vec!["sun".into()],
                },
                show_during_work: true,
            }))
        );
        assert!(parse_args(&["reminder".into(), "fire".into()]).is_err());
        assert!(needs_app(&Command::Appearance));
        assert!(!needs_app(&Command::Check(PathBuf::from("x"))));
        assert!(!needs_app(&Command::Help));
    }

    #[test]
    fn parses_an_import_folder() {
        let command = parse_args(&["import".into(), "Edge".into(), "Walker".into()])
            .unwrap()
            .unwrap();
        let Command::Import(path) = command else {
            panic!("expected an import command");
        };
        assert!(path.is_absolute());
        assert!(path.ends_with("Edge Walker"));
    }

    #[test]
    fn parses_reload_with_confirm() {
        let command = parse_args(&[
            "reload".into(),
            "pebble".into(),
            "--confirm".into(),
            "Packed".into(),
            "Stone".into(),
        ])
        .unwrap()
        .unwrap();
        let Command::Reload {
            id,
            folder,
            confirm,
        } = command
        else {
            panic!("expected a reload command");
        };
        assert_eq!(id, "pebble");
        assert!(confirm);
        assert!(folder.ends_with("Packed Stone"));
    }

    #[test]
    fn parses_author_flags() {
        let command = parse_args(&[
            "author".into(),
            "--glb".into(),
            "model.glb".into(),
            "--name".into(),
            "Pebble".into(),
            "--visit".into(),
            "in-place".into(),
            "--idle".into(),
            "idle".into(),
            "--talk".into(),
            "talk".into(),
            "--replace".into(),
        ])
        .unwrap()
        .unwrap();
        let Command::Author(args) = command else {
            panic!("expected an author command");
        };
        assert_eq!(args.name, "Pebble");
        assert!(args.replace);
        assert_eq!(args.talk_plays, 1);
        assert!(args.glb.is_absolute());
    }

    #[test]
    fn rejects_unknown_and_incomplete_commands() {
        let unknown = parse_args(&["dance".into()]).unwrap_err();
        assert_eq!(unknown, "Unknown command \"dance\".");
        assert!(parse_args(&["import".into()])
            .unwrap_err()
            .contains("folder"));
        assert!(parse_args(&["appearance".into(), "now".into()]).is_err());
        assert!(parse_args(&["author".into(), "--name".into(), "Pebble".into()]).is_err());
    }

    #[test]
    fn protocol_lines_round_trip() {
        let commands = [
            Command::Appearance,
            Command::SendAway,
            Command::Quit,
            Command::Snooze,
            Command::ResumeAppearances,
            Command::Pomodoro(PomodoroAction::Pause),
            Command::Import(PathBuf::from(r"D:\Characters\Edge Walker")),
            Command::Check(PathBuf::from(r"D:\Characters\Edge Walker")),
            Command::Reload {
                id: "pebble".into(),
                folder: PathBuf::from(r"D:\Characters\Pebble"),
                confirm: true,
            },
            Command::Remove("pebble".into()),
            Command::SettingsSet {
                key: "work-minutes".into(),
                value: "50".into(),
            },
            Command::CatalogAdd {
                key: "aside".into(),
                text: "A short look.".into(),
                long_work: false,
            },
            Command::RecentVisits,
            Command::ReminderList,
            Command::ReminderAdd(ReminderCliInput {
                text: "Call mom".into(),
                hour: 18,
                minute: 0,
                repeat: crate::personal::Repeat {
                    kind: crate::personal::RepeatKind::Weekly,
                    date: None,
                    days: vec!["sun".into()],
                },
                show_during_work: true,
            }),
            Command::SkillInstall(Harness::Cursor),
            Command::Help,
        ];
        for command in commands {
            let line = encode_line(&command).unwrap();
            assert!(line.ends_with('\n'));
            assert_eq!(decode_line(line.trim_end()), Ok(command));
        }
    }

    #[test]
    fn a_valid_package_checks_without_the_app() {
        let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pebble");
        let outcome = check_with(&folder, &reserved_context());
        assert!(outcome.ok, "{}", outcome.json());
        assert_eq!(outcome.exit_code, 0);
    }

    #[test]
    fn a_missing_package_check_returns_diagnostics() {
        let outcome = check_with(Path::new("missing-package"), &reserved_context());
        assert!(!outcome.ok);
        assert_eq!(outcome.exit_code, 1);
        let json = outcome.json();
        assert!(json.contains("diagnostics"));
        assert!(json.contains("io_error") || json.contains("invalid_package_layout"));
    }

    #[test]
    fn help_is_success_and_names_the_commands() {
        let outcome = perform_offline(&Command::Help);
        assert!(outcome.ok);
        assert!(outcome.json().contains("check"));
        assert!(outcome.json().contains("install <harness>"));
        assert!(!outcome.json().contains("\\u001b"));
    }

    fn invoke(args: &[&str]) -> Invocation {
        parse_invocation(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn json_counts_anywhere_on_the_line() {
        let first = invoke(&["--json", "select", "pebble"]);
        let last = invoke(&["select", "pebble", "--json"]);
        assert!(first.json && last.json);
        assert_eq!(first.request, Ok(Request::Run(Command::Select("pebble".into()))));
        assert_eq!(first.request, last.request);
        assert!(!invoke(&["select", "pebble"]).json);
        assert_eq!(invoke(&["--json"]).request, Ok(Request::Launch));
    }

    #[test]
    fn help_and_version_count_anywhere() {
        assert_eq!(invoke(&["--help"]).request, Ok(Request::Help(None)));
        assert_eq!(invoke(&["help"]).request, Ok(Request::Help(None)));
        assert_eq!(
            invoke(&["author", "--glb", "x", "--help"]).request,
            Ok(Request::Help(Some("author".into())))
        );
        assert_eq!(
            invoke(&["help", "settings"]).request,
            Ok(Request::Help(Some("settings".into())))
        );
        assert_eq!(invoke(&["check", "--version"]).request, Ok(Request::Version));
        assert!(invoke(&["dance", "--help"]).request.is_err());
    }

    #[test]
    fn a_usage_error_names_the_help_to_read() {
        let error = invoke(&["author", "--name", "Pebble"]).request.unwrap_err();
        let json = error.outcome().json();
        assert!(json.contains("\"exitCode\":2"));
        assert!(json.contains("\"usage\":\"aside author --help\""));
        let unknown = invoke(&["dance"]).request.unwrap_err();
        assert!(unknown.outcome().json().contains("\"usage\":\"aside help\""));
    }

    #[cfg(debug_assertions)]
    #[test]
    fn debug_visit_names_stay_on_debug_builds() {
        assert_eq!(
            parse_args(&["random".into()]).unwrap(),
            Some(Command::Random)
        );
        assert_eq!(
            parse_args(&["work-complete".into()]).unwrap(),
            Some(Command::WorkComplete)
        );
        assert_eq!(
            parse_args(&["break-complete".into()]).unwrap(),
            Some(Command::BreakComplete)
        );
    }
}
