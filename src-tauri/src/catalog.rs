use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::persist::{self, PersistError};

const CATALOG_FILE: &str = "line-catalog.json";
const SCHEMA_VERSION: u32 = 1;
const KEYS: &[&str] = &[
    "testAppearance",
    "workComplete",
    "breakComplete",
    "aside",
    "water",
    "takeBreak",
    "personalReminder",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogLine {
    pub key: String,
    pub text: String,
    #[serde(default)]
    pub long_work: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogFile {
    schema_version: u32,
    added: Vec<CatalogLine>,
}

impl Default for CatalogFile {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            added: Vec::new(),
        }
    }
}

pub fn catalog_path(data_dir: &Path) -> PathBuf {
    data_dir.join(CATALOG_FILE)
}

pub fn additions(data_dir: &Path) -> Vec<CatalogLine> {
    load(data_dir).added
}

pub fn add_line(
    data_dir: &Path,
    key: &str,
    text: &str,
    long_work: bool,
) -> Result<CatalogLine, String> {
    if !KEYS.contains(&key) {
        return Err("Choose a Trigger key.".into());
    }
    let text = text.trim();
    if text.is_empty() {
        return Err("Write a sentence.".into());
    }
    if long_work && key != "workComplete" {
        return Err("Long Work is a Tag on workComplete only.".into());
    }
    let mut file = load(data_dir);
    let line = CatalogLine {
        key: key.to_string(),
        text: text.to_string(),
        long_work,
    };
    file.added.push(line.clone());
    persist::write_json(&catalog_path(data_dir), &file).map_err(|error| match error {
        PersistError::Io(error) => error.to_string(),
        PersistError::Json(error) => error.to_string(),
    })?;
    Ok(line)
}

fn load(data_dir: &Path) -> CatalogFile {
    persist::read_json(&catalog_path(data_dir)).unwrap_or_default()
}

#[tauri::command]
pub fn get_line_catalog_additions(app: AppHandle) -> Vec<CatalogLine> {
    let runtime = app.state::<crate::Runtime>();
    additions(&runtime.data_dir)
}

#[tauri::command]
pub fn add_line_catalog_sentence(
    key: String,
    text: String,
    long_work: bool,
    app: AppHandle,
) -> Result<CatalogLine, String> {
    let runtime = app.state::<crate::Runtime>();
    add_line(&runtime.data_dir, &key, &text, long_work)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aside-catalog-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn an_added_sentence_joins_the_catalog_and_long_work_stays_on_work_complete() {
        let dir = temp_dir();
        let line = add_line(&dir, "aside", " A short look. ", false).unwrap();
        assert_eq!(line.text, "A short look.");
        assert_eq!(additions(&dir).len(), 1);
        assert!(add_line(&dir, "aside", "Too long.", true).is_err());
        assert!(add_line(&dir, "workComplete", "That stretch is done.", true).is_ok());
        assert!(add_line(&dir, "water", "There's water if you want it.", false).is_ok());
        assert!(add_line(&dir, "takeBreak", "Step away for a minute.", true).is_err());
        assert!(add_line(&dir, "personalReminder", "A note from you:", false).is_ok());
        assert_eq!(additions(&dir).len(), 4);
        let _ = std::fs::remove_dir_all(dir);
    }
}
