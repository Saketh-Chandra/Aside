use std::path::{Path, PathBuf};

use chrono::Utc;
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
    #[serde(default)]
    pub id: String,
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
    let text = validate_line(key, text, long_work)?;
    let mut file = load(data_dir);
    let line = CatalogLine {
        id: new_id(),
        key: key.to_string(),
        text,
        long_work,
    };
    file.added.push(line.clone());
    save(data_dir, &file)?;
    Ok(line)
}

pub fn update_line(
    data_dir: &Path,
    id: &str,
    key: &str,
    text: &str,
    long_work: bool,
) -> Result<CatalogLine, String> {
    let text = validate_line(key, text, long_work)?;
    let mut file = load(data_dir);
    let line = file
        .added
        .iter_mut()
        .find(|line| line.id == id)
        .ok_or_else(|| "That Line catalog sentence is gone.".to_string())?;
    line.key = key.to_string();
    line.text = text;
    line.long_work = long_work;
    let updated = line.clone();
    save(data_dir, &file)?;
    Ok(updated)
}

pub fn remove_line(data_dir: &Path, id: &str) -> Result<CatalogLine, String> {
    let mut file = load(data_dir);
    let index = file
        .added
        .iter()
        .position(|line| line.id == id)
        .ok_or_else(|| "That Line catalog sentence is gone.".to_string())?;
    let removed = file.added.remove(index);
    save(data_dir, &file)?;
    Ok(removed)
}

fn validate_line(key: &str, text: &str, long_work: bool) -> Result<String, String> {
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
    Ok(text.to_string())
}

fn new_id() -> String {
    format!(
        "{:x}{:x}",
        Utc::now().timestamp_millis(),
        rand::random::<u32>()
    )
}

fn save(data_dir: &Path, file: &CatalogFile) -> Result<(), String> {
    persist::write_json(&catalog_path(data_dir), file).map_err(|error| match error {
        PersistError::Io(error) => error.to_string(),
        PersistError::Json(error) => error.to_string(),
    })
}

fn load(data_dir: &Path) -> CatalogFile {
    let mut file: CatalogFile = persist::read_json(&catalog_path(data_dir)).unwrap_or_default();
    let mut backfilled = false;
    for line in &mut file.added {
        if line.id.trim().is_empty() {
            line.id = new_id();
            backfilled = true;
        }
    }
    if backfilled {
        let _ = save(data_dir, &file);
    }
    file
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

#[tauri::command]
pub fn update_line_catalog_sentence(
    id: String,
    key: String,
    text: String,
    long_work: bool,
    app: AppHandle,
) -> Result<CatalogLine, String> {
    let runtime = app.state::<crate::Runtime>();
    update_line(&runtime.data_dir, &id, &key, &text, long_work)
}

#[tauri::command]
pub fn remove_line_catalog_sentence(id: String, app: AppHandle) -> Result<CatalogLine, String> {
    let runtime = app.state::<crate::Runtime>();
    remove_line(&runtime.data_dir, &id)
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

    #[test]
    fn an_added_sentence_can_be_updated_and_removed_by_id() {
        let dir = temp_dir();
        let added = add_line(&dir, "aside", "First.", false).unwrap();
        assert!(!added.id.is_empty());

        let updated =
            update_line(&dir, &added.id, "workComplete", " Updated. ", true).unwrap();
        assert_eq!(updated.id, added.id);
        assert_eq!(updated.key, "workComplete");
        assert_eq!(updated.text, "Updated.");
        assert!(updated.long_work);
        assert!(update_line(&dir, &added.id, "aside", "Bad.", true).is_err());
        assert!(update_line(&dir, "missing", "aside", "Bad.", false).is_err());

        let removed = remove_line(&dir, &added.id).unwrap();
        assert_eq!(removed.id, added.id);
        assert!(additions(&dir).is_empty());
        assert!(remove_line(&dir, &added.id).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn legacy_lines_without_ids_get_stable_ids_on_load() {
        let dir = temp_dir();
        std::fs::write(
            catalog_path(&dir),
            r#"{"schemaVersion":1,"added":[{"key":"water","text":"Sip.","longWork":false}]}"#,
        )
        .unwrap();
        let first = additions(&dir);
        let second = additions(&dir);
        assert_eq!(first.len(), 1);
        assert!(!first[0].id.is_empty());
        assert_eq!(first[0].id, second[0].id);
        let _ = std::fs::remove_dir_all(dir);
    }
}
