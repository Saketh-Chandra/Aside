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

pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join(LOG_FILE)
}

pub fn append(data_dir: &Path, message: &str) {
    if let Err(error) = append_line(&log_path(data_dir), message) {
        eprintln!("failed to write the diagnostic log: {error}");
    }
}

pub fn alpha_notes_path(app: &AppHandle) -> PathBuf {
    if let Ok(path) = app
        .path()
        .resolve("ALPHA.md", tauri::path::BaseDirectory::Resource)
    {
        if path.exists() {
            return path;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Docs/ALPHA.md")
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
pub fn open_alpha_notes(app: AppHandle) -> Result<(), String> {
    let path = alpha_notes_path(&app);
    if !path.exists() {
        return Err("The alpha notes are missing.".into());
    }
    app.opener()
        .open_path(path.to_string_lossy().as_ref(), None::<&str>)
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
