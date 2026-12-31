use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

use chrono::Utc;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

const LOG_FILE: &str = "diagnostic-log.txt";
const MAX_BYTES: u64 = 200_000;
const KEEP_BYTES: usize = 64_000;
const REPO_URL: &str = "https://github.com/Saketh-Chandra/Aside";
const RELEASES_BASE_URL: &str = "https://github.com/Saketh-Chandra/Aside/releases/tag";

pub fn release_notes_url(version: &str) -> String {
    format!("{RELEASES_BASE_URL}/v{version}")
}

pub fn about_link_url(kind: &str, version: &str) -> Result<String, String> {
    match kind {
        "repository" => Ok(REPO_URL.into()),
        "issues" => Ok(format!("{REPO_URL}/issues/new/choose")),
        "security" => Ok(format!("{REPO_URL}/security/advisories/new")),
        "license" => Ok(format!("{REPO_URL}/blob/main/LICENSE")),
        "release_notes" => Ok(release_notes_url(version)),
        _ => Err(format!("Unknown About link \"{kind}\".")),
    }
}

pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join(LOG_FILE)
}

pub fn append(data_dir: &Path, message: &str) {
    if let Err(error) = append_line(&log_path(data_dir), message) {
        eprintln!("failed to write the diagnostic log: {error}");
    }
}

#[tauri::command]
pub fn export_diagnostic_log(app: AppHandle) -> Result<String, String> {
    let runtime = app.state::<crate::Runtime>();
    let path = log_path(&runtime.data_dir);
    append(&runtime.data_dir, "Exported the diagnostic log.");
    drop(runtime);
    crate::character::reveal_in_file_manager(&path)?;
    path.to_str()
        .map(str::to_string)
        .ok_or_else(|| "The diagnostic log path must be Unicode.".into())
}

#[tauri::command]
pub fn open_release_notes(app: AppHandle) -> Result<(), String> {
    let url = release_notes_url(env!("CARGO_PKG_VERSION"));
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_about_link(app: AppHandle, kind: String) -> Result<(), String> {
    let url = about_link_url(&kind, env!("CARGO_PKG_VERSION"))?;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|error| error.to_string())
}

fn append_line(path: &Path, message: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::metadata(path).map(|meta| meta.len()).unwrap_or(0) > MAX_BYTES {
        trim(path)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    let message = message.replace(['\n', '\r'], " ");
    writeln!(
        file,
        "{} {message}",
        Utc::now().format("%Y-%m-%dT%H:%M:%SZ")
    )
}

fn trim(path: &Path) -> io::Result<()> {
    let bytes = fs::read(path)?;
    let start = bytes.len().saturating_sub(KEEP_BYTES);
    let tail = &bytes[start..];
    let skip = tail
        .iter()
        .position(|byte| *byte == b'\n')
        .map(|index| index + 1)
        .unwrap_or(0);
    fs::write(path, &tail[skip..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aside-diag-{name}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn append_writes_one_line_and_flattens_breaks() {
        let dir = temp_dir("flat");
        append(&dir, "Aside started.\nStill one line.");
        let text = fs::read_to_string(log_path(&dir)).unwrap();
        assert!(text.contains("Aside started. Still one line."));
        assert_eq!(text.lines().count(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn release_notes_url_matches_tagged_github_release() {
        assert_eq!(
            release_notes_url("1.0.0-beta.1"),
            "https://github.com/Saketh-Chandra/Aside/releases/tag/v1.0.0-beta.1"
        );
    }

    #[test]
    fn about_link_url_allowlists_known_links_only() {
        assert_eq!(
            about_link_url("repository", "1.0.0-beta.1").unwrap(),
            "https://github.com/Saketh-Chandra/Aside"
        );
        assert_eq!(
            about_link_url("issues", "1.0.0-beta.1").unwrap(),
            "https://github.com/Saketh-Chandra/Aside/issues/new/choose"
        );
        assert_eq!(
            about_link_url("security", "1.0.0-beta.1").unwrap(),
            "https://github.com/Saketh-Chandra/Aside/security/advisories/new"
        );
        assert_eq!(
            about_link_url("license", "1.0.0-beta.1").unwrap(),
            "https://github.com/Saketh-Chandra/Aside/blob/main/LICENSE"
        );
        assert_eq!(
            about_link_url("release_notes", "1.0.0-beta.1").unwrap(),
            "https://github.com/Saketh-Chandra/Aside/releases/tag/v1.0.0-beta.1"
        );
        assert!(about_link_url("https://evil.example", "1.0.0-beta.1").is_err());
    }

    #[test]
    fn append_trims_a_log_that_has_grown_too_long() {
        let dir = temp_dir("trim");
        let path = log_path(&dir);
        fs::write(&path, format!("{}\n", "x".repeat(MAX_BYTES as usize))).unwrap();
        append(&dir, "kept-line");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("kept-line"));
        assert!(text.len() < MAX_BYTES as usize);
        let _ = fs::remove_dir_all(dir);
    }
}
