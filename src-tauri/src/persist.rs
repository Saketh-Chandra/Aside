use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::{de::DeserializeOwned, Serialize};

pub const SETTINGS_FILE: &str = "settings.json";
pub const TIMER_STATE_FILE: &str = "timer-state.json";
pub const RANDOM_STATE_FILE: &str = "random-state.json";
pub const REMINDER_STATE_FILE: &str = "reminder-state.json";
pub const REMINDERS_FILE: &str = "reminders.json";
pub const CHARACTER_STATE_FILE: &str = "character-state.json";
pub const CHARACTERS_DIR: &str = "characters";

#[derive(Debug)]
pub enum PersistError {
    Io(io::Error),
    Json(serde_json::Error),
}

impl std::fmt::Display for PersistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Json(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for PersistError {}

impl From<io::Error> for PersistError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for PersistError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join(SETTINGS_FILE)
}

pub fn timer_state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(TIMER_STATE_FILE)
}

pub fn random_state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(RANDOM_STATE_FILE)
}

pub fn reminder_state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(REMINDER_STATE_FILE)
}

pub fn reminders_path(data_dir: &Path) -> PathBuf {
    data_dir.join(REMINDERS_FILE)
}

pub fn character_state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(CHARACTER_STATE_FILE)
}

pub fn characters_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(CHARACTERS_DIR)
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, PersistError> {
    let bytes = fs::read(path)?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), PersistError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let payload = serde_json::to_vec_pretty(value)?;
    atomic_write(path, &payload)?;
    Ok(())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }

    replace_file(&tmp, path)
}

fn replace_file(tmp: &Path, dest: &Path) -> io::Result<()> {
    let backup = dest.with_extension("bak");
    let _ = fs::remove_file(&backup);
    if dest.exists() {
        fs::rename(dest, &backup)?;
    }

    match fs::rename(tmp, dest) {
        Ok(()) => {
            let _ = fs::remove_file(&backup);
            Ok(())
        }
        Err(error) => {
            if backup.exists() {
                let _ = fs::rename(&backup, dest);
            }
            let _ = fs::remove_file(tmp);
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Sample {
        schema_version: u32,
        label: String,
    }

    #[test]
    fn write_then_read_round_trips() {
        let dir = unique_dir();
        let path = dir.join("sample.json");
        let value = Sample {
            schema_version: 1,
            label: "aside".into(),
        };

        write_json(&path, &value).expect("write");
        let loaded: Sample = read_json(&path).expect("read");
        assert_eq!(loaded, value);
    }

    #[test]
    fn replace_overwrites_existing_file() {
        let dir = unique_dir();
        let path = dir.join("sample.json");
        write_json(
            &path,
            &Sample {
                schema_version: 1,
                label: "first".into(),
            },
        )
        .unwrap();
        write_json(
            &path,
            &Sample {
                schema_version: 1,
                label: "second".into(),
            },
        )
        .unwrap();

        let loaded: Sample = read_json(&path).unwrap();
        assert_eq!(loaded.label, "second");
        assert!(!path.with_extension("tmp").exists());
        assert!(!path.with_extension("bak").exists());
    }

    #[test]
    fn missing_file_is_an_io_error() {
        let path = unique_dir().join("missing.json");
        let result: Result<Sample, _> = read_json(&path);
        assert!(matches!(result, Err(PersistError::Io(_))));
    }

    #[test]
    fn corrupt_json_is_a_json_error() {
        let path = unique_dir().join("corrupt.json");
        fs::write(&path, "{not-json").unwrap();
        let result: Result<Sample, _> = read_json(&path);
        assert!(matches!(result, Err(PersistError::Json(_))));
    }

    fn unique_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aside-persist-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}
