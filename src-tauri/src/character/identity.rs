use super::state::{FOX_ID, SCOUT_ID};
use super::validate::{is_package_id, Diagnostic, CODE_INVALID_ID, CODE_RESERVED_ID};

/// The Package ID is the whole display name, lowercased, with every other run
/// of characters turned into one hyphen.
pub fn package_id_from_display_name(display_name: &str) -> Result<String, Diagnostic> {
    let mut slug = String::new();
    let mut pending_hyphen = false;
    for ch in display_name.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_hyphen && !slug.is_empty() {
                slug.push('-');
            }
            pending_hyphen = false;
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() {
            pending_hyphen = true;
        }
    }

    if !is_package_id(&slug) {
        return Err(
            Diagnostic::new(CODE_INVALID_ID, "That name does not make a Package ID.")
                .with_field("displayName")
                .with_remedy("Use a name with letters or digits."),
        );
    }
    Ok(slug)
}

pub fn reserved_package_id(id: &str) -> Option<Diagnostic> {
    if id == SCOUT_ID || id == FOX_ID {
        Some(
            Diagnostic::new(
                CODE_RESERVED_ID,
                format!("\"{id}\" is reserved and cannot be added."),
            )
            .with_field("displayName")
            .with_remedy("Use the whole name. Scout is reserved. Scout MK II is a different Character."),
        )
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_display_name_becomes_the_package_id() {
        assert_eq!(package_id_from_display_name("Scout").unwrap(), "scout");
        assert!(reserved_package_id("scout").is_some());
        assert_eq!(
            package_id_from_display_name("Scout MK II").unwrap(),
            "scout-mk-ii"
        );
        assert!(reserved_package_id("scout-mk-ii").is_none());
        assert_eq!(package_id_from_display_name("Fox 2").unwrap(), "fox-2");
        assert!(reserved_package_id("fox-2").is_none());
        assert_eq!(
            package_id_from_display_name("  Pebble! ").unwrap(),
            "pebble"
        );
        assert!(reserved_package_id("fox").is_some());
        assert!(package_id_from_display_name("!!!").is_err());
    }
}
