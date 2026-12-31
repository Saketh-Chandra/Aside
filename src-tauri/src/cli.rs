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
    pub no_onboarding: bool,
    pub autostart: bool,
    pub display: Option<String>,
    pub request: Result<Request, UsageError>,
}

/// `--json`, `--help`, `--version`, `--no-onboarding`, `--autostart`, and
/// `--display <target>` count anywhere on the line, so a sentence or path
/// cannot collide with them.
pub fn parse_invocation(args: &[String]) -> Invocation {
    let mut json = false;
    let mut no_onboarding = false;
    let mut autostart = false;
    let mut display: Option<String> = None;
    let mut display_error: Option<String> = None;
    let mut help = false;
    let mut version = false;
    let mut rest = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if let Some(value) = arg.strip_prefix("--display=") {
            if value.trim().is_empty() || value.contains(['\t', '\n', '\r']) {
                display_error = Some("--display needs a display index or key.".into());
            } else {
                display = Some(value.trim().to_string());
            }
            continue;
        }
        match arg.as_str() {
            "--json" => json = true,
            "--no-onboarding" => no_onboarding = true,
            "--autostart" => autostart = true,
            "--display" => match iter.next() {
                Some(value)
                    if !value.trim().is_empty()
                        && !value.starts_with("--")
                        && !value.contains(['\t', '\n', '\r']) =>
                {
                    display = Some(value.trim().to_string());
                }
                _ => {
                    display_error = Some("--display needs a display index or key.".into());
                }
            },
            "--help" | "-h" => help = true,
            "--version" => version = true,
            _ => rest.push(arg.clone()),
        }
    }
    let request = if let Some(message) = display_error {
        Err(UsageError {
            message,
            topic: rest.first().filter(|verb| cli_help::has_page(verb)).cloned(),
        })
    } else if version {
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
            Ok(Some(Command::Appearance { .. })) => Ok(Request::Run(Command::Appearance {
                display: display.clone(),
            })),
            Ok(Some(command)) => {
                if display.is_some() {
                    Err(UsageError {
                        message: "--display can only be used when launching Aside or with `aside appearance`.".into(),
                        topic: rest.first().filter(|verb| cli_help::has_page(verb)).cloned(),
                    })
                } else {
                    Ok(Request::Run(command))
                }
            }
            Ok(None) => Ok(Request::Launch),
            Err(message) => Err(UsageError {
                message,
                topic: rest.first().filter(|verb| cli_help::has_page(verb)).cloned(),
            }),
        }
    };
    Invocation {
        json,
        no_onboarding,
        autostart,
        display,
        request,
    }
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
    Appearance {
        display: Option<String>,
    },
    Displays,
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
    CatalogEdit {
        id: String,
        key: String,
        text: String,
        long_work: bool,
    },
    CatalogRemove(String),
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
        Command::Appearance { .. } => "appearance",
        Command::Displays => "displays",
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
        Command::CatalogList
        | Command::CatalogAdd { .. }
        | Command::CatalogEdit { .. }
        | Command::CatalogRemove(_) => "catalog",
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
        "appearance" => bare(args, Command::Appearance { display: None })?,
        "displays" => bare(args, Command::Displays)?,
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
    if let Some(display) = line.strip_prefix("appearance\t") {
        let trimmed = display.trim();
        if trimmed.is_empty() || trimmed.contains(['\t', '\n', '\r']) {
            return Err("appearance display selector is invalid.".into());
        }
        return Ok(Command::Appearance {
            display: Some(trimmed.to_string()),
        });
    }
    if let Some(rest) = line.strip_prefix("catalog\tedit\t") {
        let mut parts = rest.splitn(4, '\t');
        let id = parts.next().unwrap_or("");
        let key = parts.next().unwrap_or("");
        let long_work = parts.next().unwrap_or("");
        let text = parts.next().unwrap_or("");
        if id.is_empty()
            || key.is_empty()
            || text.is_empty()
            || (long_work != "0" && long_work != "1")
        {
            return Err("catalog edit needs an id, a Trigger key, and a sentence.".into());
        }
        return Ok(Command::CatalogEdit {
            id: id.to_string(),
            key: key.to_string(),
            text: text.to_string(),
            long_work: long_work == "1",
        });
    }
    if let Some(id) = line.strip_prefix("catalog\tremove\t") {
        return Ok(Command::CatalogRemove(require_token(id, "catalog remove")?));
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
        "appearance" => Ok(Command::Appearance { display: None }),
        "displays" => Ok(Command::Displays),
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillStatus {
    pub harness: &'static str,
    pub path: String,
    pub installed: bool,
}

const ALL_HARNESSES: [Harness; 3] = [Harness::Cursor, Harness::Claude, Harness::Codex];

fn install_skill(harness: Harness) -> Outcome {
    let Some(home) = home_dir() else {
        return Outcome::fail("skill", "The home directory is not available.");
    };
    match install_skill_to(&home, harness) {
        Ok(path) => Outcome::ok("skill")
            .field("harness", harness_name(harness))
            .field("path", path),
        Err(message) => Outcome::fail("skill", message),
    }
}

pub(crate) fn install_skill_to(home: &Path, harness: Harness) -> Result<String, String> {
    let dir = harness_dir(home, harness);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join("SKILL.md");
    fs::write(&path, include_str!("../resources/aside-skill/SKILL.md"))
        .map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

pub(crate) fn skill_status_in(home: &Path) -> Vec<SkillStatus> {
    ALL_HARNESSES
        .into_iter()
        .map(|harness| {
            let path = harness_dir(home, harness).join("SKILL.md");
            SkillStatus {
                harness: harness_name(harness),
                installed: path.is_file(),
                path: path.to_string_lossy().to_string(),
            }
        })
        .collect()
}

#[tauri::command]
pub fn get_skill_status() -> Vec<SkillStatus> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    skill_status_in(&home)
}

#[tauri::command]
pub fn install_aside_skill(harness: String) -> Result<SkillStatus, String> {
    let harness = parse_harness(&harness)?;
    let home = home_dir().ok_or_else(|| "The home directory is not available.".to_string())?;
    let path = install_skill_to(&home, harness)?;
    Ok(SkillStatus {
        harness: harness_name(harness),
        path,
        installed: true,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliStatus {
    pub platform: &'static str,
    pub target_path: String,
    pub exe_path: String,
    pub installed: bool,
    pub detail: String,
}

#[tauri::command]
pub async fn get_cli_status() -> CliStatus {
    tauri::async_runtime::spawn_blocking(|| {
        let exe = env::current_exe().ok();
        cli_status_for(exe.as_deref())
    })
    .await
    .unwrap_or_else(|error| CliStatus {
        platform: current_cli_platform(),
        target_path: String::new(),
        exe_path: String::new(),
        installed: false,
        detail: format!("Could not check CLI status: {error}"),
    })
}

#[tauri::command]
pub async fn install_aside_cli() -> Result<CliStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let exe = env::current_exe().map_err(|error| error.to_string())?;
        install_cli_for(&exe)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn current_cli_platform() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "other"
    }
}

#[cfg(windows)]
fn cli_status_for(exe: Option<&Path>) -> CliStatus {
    let Some(exe) = exe else {
        return CliStatus {
            platform: "windows",
            target_path: String::new(),
            exe_path: String::new(),
            installed: false,
            detail: "Could not locate aside.exe.".into(),
        };
    };
    let Some(exe_dir) = exe.parent() else {
        return CliStatus {
            platform: "windows",
            target_path: String::new(),
            exe_path: exe.to_string_lossy().to_string(),
            installed: false,
            detail: "Could not locate the folder containing aside.exe.".into(),
        };
    };
    let bin_dir = exe_dir.join("bin");
    let cmd_path = bin_dir.join("aside.cmd");
    let sh_path = bin_dir.join("aside");
    let launchers_exist = cmd_path.is_file() && sh_path.is_file();
    let (on_path, path_error) = match windows_user_path_contains(&bin_dir) {
        Ok(present) => (present, None),
        Err(error) => (false, Some(error)),
    };
    let installed = launchers_exist && on_path;
    let detail = if let Some(error) = path_error {
        format!("Could not read your user PATH: {error}")
    } else if installed {
        "On your user PATH. Open a new terminal if it does not resolve yet.".into()
    } else if launchers_exist {
        "Launchers exist, but this folder is not on your user PATH yet.".into()
    } else {
        "Installs aside.cmd and aside beside aside.exe and adds that bin folder to your user PATH."
            .into()
    };
    CliStatus {
        platform: "windows",
        target_path: bin_dir.to_string_lossy().to_string(),
        exe_path: exe.to_string_lossy().to_string(),
        installed,
        detail,
    }
}

#[cfg(windows)]
fn install_cli_for(exe: &Path) -> Result<CliStatus, String> {
    let exe_dir = exe
        .parent()
        .ok_or_else(|| "Could not locate the folder containing aside.exe.".to_string())?;
    let bin_dir = exe_dir.join("bin");
    write_windows_launchers(&bin_dir)?;
    add_to_windows_user_path(&bin_dir)?;
    Ok(CliStatus {
        platform: "windows",
        target_path: bin_dir.to_string_lossy().to_string(),
        exe_path: exe.to_string_lossy().to_string(),
        installed: true,
        detail: "Added to your user PATH. Open a new terminal to use aside.".into(),
    })
}

#[cfg(any(windows, test))]
fn write_windows_launchers(bin_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(bin_dir).map_err(|error| error.to_string())?;
    fs::write(
        bin_dir.join("aside.cmd"),
        include_str!("../windows/bin/aside.cmd"),
    )
    .map_err(|error| error.to_string())?;
    fs::write(bin_dir.join("aside"), include_str!("../windows/bin/aside"))
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// Reads and checks the user PATH strictly inside PowerShell so Windows
/// PowerShell 5.1 pipe encoding never corrupts non-ASCII entries.
/// Exit 0 means present, exit 10 means absent; anything else is an error.
#[cfg(windows)]
fn windows_user_path_contains(bin_dir: &Path) -> Result<bool, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$target = $env:ASIDE_CLI_BIN_DIR.TrimEnd('\')
if ([string]::IsNullOrWhiteSpace($target)) { throw 'Missing bin directory.' }
$current = [Environment]::GetEnvironmentVariable('Path', 'User')
if ([string]::IsNullOrEmpty($current)) { exit 10 }
foreach ($part in ($current -split ';')) {
    if ($part.Trim().TrimEnd('\') -ieq $target) { exit 0 }
}
exit 10
"#;
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", SCRIPT])
        .env("ASIDE_CLI_BIN_DIR", bin_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| error.to_string())?;
    match output.status.code() {
        Some(0) => Ok(true),
        Some(10) => Ok(false),
        _ => {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(if message.is_empty() {
                "PowerShell failed while reading user PATH.".into()
            } else {
                message
            })
        }
    }
}

/// Reads, deduplicates, appends, and writes the user PATH strictly inside
/// PowerShell using native UTF-16 .NET strings. `$ErrorActionPreference = 'Stop'`
/// aborts before writing if reading fails, so existing entries are never dropped
/// or corrupted by redirected pipe encoding.
#[cfg(windows)]
fn add_to_windows_user_path(bin_dir: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$target = $env:ASIDE_CLI_BIN_DIR.TrimEnd('\')
if ([string]::IsNullOrWhiteSpace($target)) { throw 'Missing bin directory.' }
$current = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($null -eq $current) { $current = '' }
$parts = New-Object System.Collections.Generic.List[string]
foreach ($part in ($current -split ';')) {
    $trimmed = $part.Trim()
    if ([string]::IsNullOrWhiteSpace($trimmed)) { continue }
    if ($trimmed.TrimEnd('\') -ieq $target) { continue }
    $parts.Add($trimmed)
}
$parts.Add($target)
[Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
"#;
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", SCRIPT])
        .env("ASIDE_CLI_BIN_DIR", bin_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if message.is_empty() {
            "Failed to update user PATH.".into()
        } else {
            message
        });
    }
    Ok(())
}

#[cfg(any(target_os = "macos", test))]
const MACOS_CLI_LINK: &str = "/usr/local/bin/aside";

#[cfg(any(target_os = "macos", test))]
fn resolve_macos_exe_target(exe: &Path) -> Result<PathBuf, String> {
    let resolved = fs::canonicalize(exe).map_err(|error| error.to_string())?;
    if resolved == Path::new(MACOS_CLI_LINK) {
        return Err("Refusing to point /usr/local/bin/aside at itself.".into());
    }
    Ok(resolved)
}

#[cfg(target_os = "macos")]
fn cli_status_for(exe: Option<&Path>) -> CliStatus {
    let Some(exe) = exe else {
        return CliStatus {
            platform: "macos",
            target_path: MACOS_CLI_LINK.into(),
            exe_path: String::new(),
            installed: false,
            detail: "Could not locate the Aside executable.".into(),
        };
    };
    let resolved_exe = fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    let link_exists = fs::symlink_metadata(MACOS_CLI_LINK).is_ok();
    let resolved_link = fs::canonicalize(MACOS_CLI_LINK).ok();
    let installed = resolved_link.as_deref() == Some(resolved_exe.as_path());
    let detail = if installed {
        "Linked to this copy of Aside.".into()
    } else if link_exists {
        "Links to a different copy of Aside. Setting up updates it (asks for your password)."
            .into()
    } else {
        "Links /usr/local/bin/aside to this app (asks for your password).".into()
    };
    CliStatus {
        platform: "macos",
        target_path: MACOS_CLI_LINK.into(),
        exe_path: resolved_exe.to_string_lossy().to_string(),
        installed,
        detail,
    }
}

#[cfg(target_os = "macos")]
fn install_cli_for(exe: &Path) -> Result<CliStatus, String> {
    let resolved_exe = resolve_macos_exe_target(exe)?;
    let shell = format!(
        "mkdir -p /usr/local/bin && ln -sf {} {}",
        escape_sh_single_quoted(&resolved_exe.to_string_lossy()),
        MACOS_CLI_LINK
    );
    let script = format!(
        "do shell script \"{}\" with administrator privileges",
        escape_applescript_string(&shell)
    );
    let output = std::process::Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if message.is_empty() {
            "Could not link /usr/local/bin/aside.".into()
        } else {
            message
        });
    }
    Ok(cli_status_for(Some(&resolved_exe)))
}

#[cfg(any(target_os = "macos", test))]
fn escape_sh_single_quoted(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

#[cfg(any(target_os = "macos", test))]
fn escape_applescript_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(not(any(windows, target_os = "macos")))]
fn cli_status_for(exe: Option<&Path>) -> CliStatus {
    CliStatus {
        platform: "other",
        target_path: String::new(),
        exe_path: exe
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default(),
        installed: false,
        detail: "Automatic CLI setup is available on Windows and macOS.".into(),
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn install_cli_for(_exe: &Path) -> Result<CliStatus, String> {
    Err("Automatic CLI setup is available on Windows and macOS.".into())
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
        Command::Appearance { display: None } => "appearance".into(),
        Command::Appearance {
            display: Some(display),
        } => format!("appearance\t{display}"),
        Command::Displays => "displays".into(),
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
        Command::CatalogEdit {
            id,
            key,
            text,
            long_work,
        } => format!(
            "catalog\tedit\t{id}\t{key}\t{}\t{text}",
            if *long_work { "1" } else { "0" }
        ),
        Command::CatalogRemove(id) => format!("catalog\tremove\t{id}"),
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
    let Some(action) = args.first().map(String::as_str) else {
        return Err("catalog needs list, add, edit, or remove.".into());
    };
    match action {
        "list" if args.len() == 1 => Ok(Command::CatalogList),
        "list" => Err(format!("Unexpected argument \"{}\".", args[1])),
        "add" => {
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
        "edit" => {
            let (long_work, rest) = take_flag(&args[1..], "--long-work");
            if rest.is_empty() {
                return Err("catalog edit needs an id, a Trigger key, and a sentence.".into());
            }
            if rest.len() == 1 {
                return Err("catalog edit needs a Trigger key and a sentence.".into());
            }
            if rest.len() == 2 {
                return Err("catalog edit needs a sentence.".into());
            }
            let text = rest[2..].join(" ");
            if rest[0].contains(['\t', '\n', '\r'])
                || rest[1].contains(['\t', '\n', '\r'])
                || text.contains(['\t', '\n', '\r'])
            {
                return Err("The sentence cannot contain tabs or newlines.".into());
            }
            Ok(Command::CatalogEdit {
                id: rest[0].clone(),
                key: rest[1].clone(),
                text,
                long_work,
            })
        }
        "remove" => {
            if args.len() != 2 || args[1].is_empty() {
                return Err("catalog remove needs an id.".into());
            }
            if args[1].contains(['\t', '\n', '\r']) {
                return Err("The catalog id cannot contain tabs or newlines.".into());
            }
            Ok(Command::CatalogRemove(args[1].clone()))
        }
        _ => Err("catalog needs list, add, edit, or remove.".into()),
    }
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
            Some(Command::Appearance { display: None })
        );
        assert_eq!(
            parse_args(&["displays".into()]).unwrap(),
            Some(Command::Displays)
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
        assert!(needs_app(&Command::Appearance { display: None }));
        assert!(needs_app(&Command::Displays));
        let launch_override = parse_invocation(&["--display".into(), "2".into()]);
        assert_eq!(launch_override.display.as_deref(), Some("2"));
        assert_eq!(launch_override.request, Ok(Request::Launch));
        let one_shot = parse_invocation(&[
            "appearance".into(),
            "--display=2".into(),
        ]);
        assert_eq!(
            one_shot.request,
            Ok(Request::Run(Command::Appearance {
                display: Some("2".into()),
            }))
        );
        let misplaced = parse_invocation(&["quit".into(), "--display".into(), "2".into()]);
        assert!(misplaced.request.is_err());
        let missing_value = parse_invocation(&["--display".into()]);
        assert!(missing_value.request.is_err());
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
            Command::Appearance { display: None },
            Command::Appearance {
                display: Some("2".into()),
            },
            Command::Displays,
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
            Command::CatalogEdit {
                id: "c1".into(),
                key: "workComplete".into(),
                text: "Long stretch done.".into(),
                long_work: true,
            },
            Command::CatalogRemove("c1".into()),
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
    fn autostart_flag_keeps_launch_request() {
        let parsed = invoke(&["--autostart"]);
        assert!(parsed.autostart);
        assert!(!parsed.no_onboarding);
        assert_eq!(parsed.request, Ok(Request::Launch));
        let plain = invoke(&[]);
        assert!(!plain.autostart);
        assert!(!plain.no_onboarding);
        assert_eq!(plain.request, Ok(Request::Launch));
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

    #[test]
    fn installs_skill_and_reports_status_in_home_dir() {
        let dir = std::env::temp_dir().join(format!(
            "aside-skill-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let before = skill_status_in(&dir);
        assert_eq!(before.len(), 3);
        assert!(before.iter().all(|status| !status.installed));

        let path = install_skill_to(&dir, Harness::Cursor).unwrap();
        assert!(Path::new(&path).is_file());
        let after = skill_status_in(&dir);
        assert!(after.iter().find(|s| s.harness == "cursor").unwrap().installed);
        assert!(!after.iter().find(|s| s.harness == "claude").unwrap().installed);
        assert!(!after.iter().find(|s| s.harness == "codex").unwrap().installed);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writes_windows_launchers_into_bin_dir() {
        let dir = std::env::temp_dir().join(format!(
            "aside-bin-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        write_windows_launchers(&dir).unwrap();
        assert!(dir.join("aside.cmd").is_file());
        assert!(dir.join("aside").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolves_macos_exe_target_without_self_link() {
        let exe = env::current_exe().unwrap();
        let resolved = resolve_macos_exe_target(&exe).unwrap();
        assert_eq!(resolved, fs::canonicalize(&exe).unwrap());
    }

    #[test]
    fn escapes_macos_link_command_safely() {
        assert_eq!(
            escape_sh_single_quoted("/Applications/My's Aside.app/Contents/MacOS/aside"),
            "'/Applications/My'\"'\"'s Aside.app/Contents/MacOS/aside'"
        );
        assert_eq!(
            escape_applescript_string(r#"ln -sf "a\b" /usr/local/bin/aside"#),
            r#"ln -sf \"a\\b\" /usr/local/bin/aside"#
        );
    }
}
