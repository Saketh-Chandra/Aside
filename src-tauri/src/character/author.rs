use std::{fs, path::Path};

use serde_json::{json, Value};

use super::validate::{
    Diagnostic, CODE_INVALID_VISIT, CODE_MANIFEST_INVALID_JSON, PACKAGE_FORMAT_LISTS,
    PACKAGE_FORMAT_PLAYS, PACKAGE_FORMAT_REMINDERS,
};

pub const AUTHORED_MODEL: &str = "character.glb";
pub const AUTHORED_VERSION: &str = "0.1.0";

pub struct AuthorRequest<'a> {
    pub display_name: &'a str,
    pub package_id: &'a str,
    pub visit: &'a str,
    pub idle: &'a str,
    pub talk: &'a str,
    pub entrance: Option<&'a str>,
    pub talk_plays: u32,
    pub entrance_plays: u32,
    pub idle_plays: Option<u32>,
    pub glb: &'a [u8],
    pub installed_manifest: Option<&'a Value>,
}

pub fn write_authored_package(
    dir: &Path,
    request: &AuthorRequest<'_>,
) -> Result<(), Vec<Diagnostic>> {
    if request.visit != "walk-on" && request.visit != "in-place" {
        return Err(vec![Diagnostic::new(
            CODE_INVALID_VISIT,
            "Choose walk-on or in-place.",
        )
        .with_field("visit")]);
    }
    if request.idle.trim().is_empty() || request.talk.trim().is_empty() {
        return Err(vec![Diagnostic::new(
            CODE_MANIFEST_INVALID_JSON,
            "Choose an idle Clip and a talk Clip.",
        )
        .with_field("animations")]);
    }
    if request.visit == "walk-on" && request.entrance.unwrap_or("").trim().is_empty() {
        return Err(vec![Diagnostic::new(
            CODE_MANIFEST_INVALID_JSON,
            "Choose the entrance Clip. It is stored as walk, whether the Clip is a walk, a fly, or a swing.",
        )
        .with_field("animations.walk")]);
    }
    require_play_count(request.talk_plays, "plays.talk")?;
    if request.visit == "walk-on" {
        require_play_count(request.entrance_plays, "plays.walk")?;
    }
    if let Some(idle) = request.idle_plays {
        require_play_count(idle, "plays.idle")?;
    }

    let mut animations = json!({
        "idle": request.idle,
        "talk": request.talk,
    });
    if request.visit == "walk-on" {
        animations["walk"] = json!(request.entrance.unwrap_or(""));
    }

    let installed_format = request
        .installed_manifest
        .and_then(|installed| installed.get("format"))
        .and_then(Value::as_u64)
        .unwrap_or(1) as u32;
    let installed_dialogue = request
        .installed_manifest
        .and_then(|installed| installed.get("dialogue"))
        .filter(|dialogue| !dialogue.is_null())
        .cloned();
    let defaults = request.talk_plays == 1
        && request.idle_plays.is_none()
        && (request.visit != "walk-on" || request.entrance_plays == 1);
    let reminder_lines = installed_dialogue
        .as_ref()
        .is_some_and(dialogue_has_reminder_keys);
    let (format, dialogue) = if reminder_lines || installed_format == PACKAGE_FORMAT_REMINDERS {
        (
            PACKAGE_FORMAT_REMINDERS,
            installed_dialogue.as_ref().map(dialogue_as_lists),
        )
    } else if defaults {
        let format = if installed_dialogue.is_some() && installed_format != 1 {
            PACKAGE_FORMAT_LISTS
        } else {
            1
        };
        (format, installed_dialogue)
    } else {
        (
            PACKAGE_FORMAT_PLAYS,
            installed_dialogue.as_ref().map(dialogue_as_lists),
        )
    };

    let mut version = AUTHORED_VERSION.to_string();
    let mut manifest = json!({
        "format": format,
        "id": request.package_id,
        "displayName": request.display_name.trim(),
        "version": version,
        "model": AUTHORED_MODEL,
        "visit": [request.visit],
        "animations": animations,
    });
    if format == PACKAGE_FORMAT_PLAYS || format == PACKAGE_FORMAT_REMINDERS {
        let mut plays = json!({ "talk": request.talk_plays });
        if request.visit == "walk-on" {
            plays["walk"] = json!(request.entrance_plays);
        }
        if let Some(idle) = request.idle_plays {
            plays["idle"] = json!(idle);
        }
        manifest["plays"] = plays;
    }
    if let Some(dialogue) = dialogue {
        manifest["dialogue"] = dialogue;
    }

    if let Some(installed) = request.installed_manifest {
        if let Some(installed_version) = installed.get("version").and_then(Value::as_str) {
            version = installed_version.to_string();
            manifest["version"] = json!(version);
        }
        if let Some(author) = installed.get("author") {
            manifest["author"] = author.clone();
        }
        if let Some(description) = installed.get("description") {
            manifest["description"] = description.clone();
        }
    }

    fs::create_dir_all(dir).map_err(|error| {
        vec![Diagnostic::new(
            super::validate::CODE_IO_ERROR,
            error.to_string(),
        )]
    })?;
    fs::write(dir.join(AUTHORED_MODEL), request.glb).map_err(|error| {
        vec![Diagnostic::new(
            super::validate::CODE_IO_ERROR,
            error.to_string(),
        )]
    })?;
    fs::write(
        dir.join(super::validate::MANIFEST_FILE),
        serde_json::to_vec_pretty(&manifest).map_err(|error| {
            vec![Diagnostic::new(
                CODE_MANIFEST_INVALID_JSON,
                error.to_string(),
            )]
        })?,
    )
    .map_err(|error| {
        vec![Diagnostic::new(
            super::validate::CODE_IO_ERROR,
            error.to_string(),
        )]
    })?;
    Ok(())
}

fn require_play_count(count: u32, field: &str) -> Result<(), Vec<Diagnostic>> {
    if count >= 1 {
        return Ok(());
    }
    Err(vec![Diagnostic::new(
        CODE_MANIFEST_INVALID_JSON,
        "A Play count is a whole number of at least 1. Zero is not a count.",
    )
    .with_field(field)])
}

fn dialogue_has_reminder_keys(dialogue: &Value) -> bool {
    dialogue.get("water").is_some() || dialogue.get("takeBreak").is_some()
}

fn dialogue_as_lists(dialogue: &Value) -> Value {
    let Some(object) = dialogue.as_object() else {
        return dialogue.clone();
    };
    let mut lists = serde_json::Map::new();
    for (key, entry) in object {
        let value = match entry {
            Value::String(text) => json!([text]),
            other => other.clone(),
        };
        lists.insert(key.clone(), value);
    }
    Value::Object(lists)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::glb::encode_glb;
    use crate::character::validate::{validate_package, ValidationContext};

    fn idle_glb() -> Vec<u8> {
        encode_glb(
            r#"{"asset":{"version":"2.0"},"animations":[{"name":"Idle","channels":[],"samplers":[]},{"name":"Swing","channels":[],"samplers":[]}]}"#,
            &[],
        )
    }

    #[test]
    fn a_new_model_is_a_format_1_package_with_no_dialogue() {
        let dir = std::env::temp_dir().join(format!(
            "aside-author-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let glb = idle_glb();
        write_authored_package(
            &dir,
            &AuthorRequest {
                display_name: "Little Pebble",
                package_id: "little-pebble",
                visit: "walk-on",
                idle: "Idle",
                talk: "Idle",
                entrance: Some("Swing"),
                talk_plays: 1,
                entrance_plays: 1,
                idle_plays: None,
                glb: &glb,
                installed_manifest: None,
            },
        )
        .unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(manifest["format"], 1);
        assert!(manifest.get("dialogue").is_none());
        assert_eq!(manifest["animations"]["walk"], "Swing");
        let validated = validate_package(&dir, &ValidationContext::default()).unwrap();
        assert_eq!(validated.manifest.id, "little-pebble");
        assert!(validated.manifest.dialogue.test_appearance.is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_edit_keeps_the_installed_dialogue() {
        let dir = std::env::temp_dir().join(format!(
            "aside-author-edit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let installed = json!({
            "format": 2,
            "version": "0.3.0",
            "dialogue": { "aside": ["Still here.", "Still the stone."] },
            "author": "Ada"
        });
        let glb = idle_glb();
        write_authored_package(
            &dir,
            &AuthorRequest {
                display_name: "Little Pebble",
                package_id: "little-pebble",
                visit: "in-place",
                idle: "Idle",
                talk: "Idle",
                entrance: None,
                talk_plays: 1,
                entrance_plays: 1,
                idle_plays: None,
                glb: &glb,
                installed_manifest: Some(&installed),
            },
        )
        .unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(manifest["format"], 2);
        assert_eq!(manifest["version"], "0.3.0");
        assert_eq!(manifest["author"], "Ada");
        assert_eq!(manifest["dialogue"]["aside"][0], "Still here.");
        assert!(manifest["animations"].get("walk").is_none());
        validate_package(&dir, &ValidationContext::default()).expect("edited package stays valid");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_play_count_keeps_sentences_and_writes_format_3() {
        let dir = std::env::temp_dir().join(format!(
            "aside-author-plays-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let installed = json!({
            "format": 1,
            "version": "0.2.0",
            "dialogue": { "aside": "Still here." }
        });
        write_authored_package(
            &dir,
            &AuthorRequest {
                display_name: "Little Pebble",
                package_id: "little-pebble",
                visit: "walk-on",
                idle: "Idle",
                talk: "Idle",
                entrance: Some("Swing"),
                talk_plays: 2,
                entrance_plays: 1,
                idle_plays: Some(1),
                glb: &idle_glb(),
                installed_manifest: Some(&installed),
            },
        )
        .unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(manifest["format"], 3);
        assert_eq!(manifest["plays"]["talk"], 2);
        assert_eq!(manifest["plays"]["walk"], 1);
        assert_eq!(manifest["plays"]["idle"], 1);
        assert_eq!(manifest["dialogue"]["aside"][0], "Still here.");
        validate_package(&dir, &ValidationContext::default()).expect("format 3 keeps the sentence");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn clearing_play_counts_keeps_the_lists_as_format_2() {
        let dir = std::env::temp_dir().join(format!(
            "aside-author-clear-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let installed = json!({
            "format": 3,
            "dialogue": { "aside": ["Still here.", "Still the stone."] },
            "plays": { "talk": 2, "walk": 1, "idle": 1 }
        });
        write_authored_package(
            &dir,
            &AuthorRequest {
                display_name: "Little Pebble",
                package_id: "little-pebble",
                visit: "in-place",
                idle: "Idle",
                talk: "Idle",
                entrance: None,
                talk_plays: 1,
                entrance_plays: 1,
                idle_plays: None,
                glb: &idle_glb(),
                installed_manifest: Some(&installed),
            },
        )
        .unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(manifest["format"], 2);
        assert!(manifest.get("plays").is_none());
        assert_eq!(manifest["dialogue"]["aside"][1], "Still the stone.");
        validate_package(&dir, &ValidationContext::default()).expect("defaults return to format 2");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn water_or_take_break_lines_write_format_4() {
        let dir = std::env::temp_dir().join(format!(
            "aside-author-reminders-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let installed = json!({
            "format": 3,
            "dialogue": {
                "aside": ["Still here."],
                "water": ["There's water if you want it."]
            },
            "plays": { "talk": 1 }
        });
        write_authored_package(
            &dir,
            &AuthorRequest {
                display_name: "Little Pebble",
                package_id: "little-pebble",
                visit: "in-place",
                idle: "Idle",
                talk: "Idle",
                entrance: None,
                talk_plays: 1,
                entrance_plays: 1,
                idle_plays: None,
                glb: &idle_glb(),
                installed_manifest: Some(&installed),
            },
        )
        .unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(manifest["format"], 4);
        assert_eq!(manifest["plays"]["talk"], 1);
        assert_eq!(manifest["dialogue"]["water"][0], "There's water if you want it.");
        validate_package(&dir, &ValidationContext::default()).expect("format 4 keeps water lines");
        let _ = fs::remove_dir_all(dir);
    }
}
