use serde::{Deserialize, Serialize};

use crate::persist::{self, PersistError};

use super::validate::is_package_id;

pub const CHARACTER_STATE_SCHEMA_VERSION: u32 = 1;
pub const SCOUT_ID: &str = "scout";
pub const FOX_ID: &str = "fox";
pub const SPIDER_MAN_ID: &str = "spider-man";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterState {
    pub schema_version: u32,
    pub selected_id: String,
    #[serde(default)]
    pub disabled_ids: Vec<String>,
}

impl Default for CharacterState {
    fn default() -> Self {
        Self {
            schema_version: CHARACTER_STATE_SCHEMA_VERSION,
            selected_id: SCOUT_ID.to_string(),
            disabled_ids: Vec::new(),
        }
    }
}

impl CharacterState {
    pub fn parse_or_default(value: Result<Self, PersistError>) -> Self {
        match value {
            Ok(state) => state.validated_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn validated_or_default(self) -> Self {
        if self.schema_version != CHARACTER_STATE_SCHEMA_VERSION {
            return Self::default();
        }

        let selected_id = if is_package_id(&self.selected_id) {
            self.selected_id
        } else {
            SCOUT_ID.to_string()
        };
        let mut disabled_ids: Vec<String> = self
            .disabled_ids
            .into_iter()
            .filter(|id| is_package_id(id) && id != SCOUT_ID)
            .collect();
        disabled_ids.sort();
        disabled_ids.dedup();

        Self {
            schema_version: CHARACTER_STATE_SCHEMA_VERSION,
            selected_id,
            disabled_ids,
        }
    }

    pub fn is_disabled(&self, id: &str) -> bool {
        id != SCOUT_ID && self.disabled_ids.iter().any(|disabled| disabled == id)
    }

    pub fn set_disabled(&mut self, id: &str, disabled: bool) {
        if id == SCOUT_ID {
            return;
        }
        self.disabled_ids.retain(|existing| existing != id);
        if disabled {
            self.disabled_ids.push(id.to_string());
            self.disabled_ids.sort();
        }
        if disabled && self.selected_id == id {
            self.selected_id = SCOUT_ID.to_string();
        }
    }

    pub fn select(&mut self, id: &str) {
        self.selected_id = id.to_string();
        self.disabled_ids.retain(|existing| existing != id);
    }

    pub fn forget(&mut self, id: &str) {
        self.disabled_ids.retain(|existing| existing != id);
        if self.selected_id == id {
            self.selected_id = SCOUT_ID.to_string();
        }
    }
}

pub fn load_state(path: &std::path::Path) -> CharacterState {
    CharacterState::parse_or_default(persist::read_json(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_scout() {
        let state = CharacterState::default();
        assert_eq!(state.selected_id, SCOUT_ID);
        assert!(state.disabled_ids.is_empty());
    }

    #[test]
    fn scout_cannot_be_disabled() {
        let mut state = CharacterState::default();
        state.set_disabled(SCOUT_ID, true);
        assert!(!state.is_disabled(SCOUT_ID));
        assert_eq!(state.selected_id, SCOUT_ID);
    }

    #[test]
    fn disabling_the_selection_falls_back_to_scout() {
        let mut state = CharacterState {
            schema_version: 1,
            selected_id: "sleepy-robot".into(),
            disabled_ids: Vec::new(),
        };
        state.set_disabled("sleepy-robot", true);
        assert_eq!(state.selected_id, SCOUT_ID);
        assert!(state.is_disabled("sleepy-robot"));
        state.set_disabled("sleepy-robot", false);
        assert_eq!(state.selected_id, SCOUT_ID);
        assert!(!state.is_disabled("sleepy-robot"));
    }

    #[test]
    fn unknown_schema_resets() {
        let state = CharacterState {
            schema_version: 9,
            selected_id: "sleepy-robot".into(),
            disabled_ids: vec!["sleepy-robot".into()],
        };
        assert_eq!(state.validated_or_default(), CharacterState::default());
    }
}
