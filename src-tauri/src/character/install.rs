use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use super::validate::{
    enumerate_package, is_link, read_nofollow, Diagnostic, CODE_IO_ERROR, MAX_PACKAGE_BYTES,
};

pub fn staging_path(characters_root: &Path, id: &str) -> PathBuf {
    characters_root.join(".staging").join(id)
}

pub fn backup_path(characters_root: &Path, id: &str) -> PathBuf {
    characters_root.join(".backup").join(id)
}

pub fn copy_package(source: &Path, dest: &Path) -> Result<(), Vec<Diagnostic>> {
    let files = enumerate_package(source)?;
    if let Err(error) = fs::create_dir_all(dest) {
        return Err(vec![Diagnostic::io(dest, error)]);
    }

    let mut total: u64 = 0;
    let mut diagnostics = Vec::new();
    for file in files {
        let bytes = match read_nofollow(&file.path) {
            Ok(bytes) => bytes,
            Err(diagnostic) => {
                diagnostics.push(diagnostic);
                continue;
            }
        };
        total = total.saturating_add(bytes.len() as u64);
        if total > MAX_PACKAGE_BYTES {
            diagnostics.push(
                Diagnostic::new(
                    super::validate::CODE_PACKAGE_TOO_LARGE,
                    format!("The Character Package is larger than {MAX_PACKAGE_BYTES} bytes."),
                )
                .with_path(file.name.clone()),
            );
            continue;
        }

        let dest_file = dest.join(&file.name);
        if let Err(error) = write_file(&dest_file, &bytes) {
            diagnostics.push(Diagnostic::io(&dest_file, error));
        }
    }

    if !diagnostics.is_empty() {
        let _ = remove_dir_nofollow(dest);
        return Err(diagnostics);
    }
    Ok(())
}

pub fn replace_installed(staging: &Path, dest: &Path) -> Result<(), Diagnostic> {
    let parent = dest.parent().ok_or_else(|| {
        Diagnostic::new(
            CODE_IO_ERROR,
            "Installed Package path is missing a parent folder.",
        )
        .with_path(dest.display().to_string())
    })?;
    let id = dest
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("character");
    let backup = backup_path(parent, id);
    if let Some(backup_parent) = backup.parent() {
        fs::create_dir_all(backup_parent).map_err(|error| Diagnostic::io(backup_parent, error))?;
    }
    let _ = remove_dir_nofollow(&backup);

    if dest.exists() {
        fs::rename(dest, &backup).map_err(|error| Diagnostic::io(dest, error))?;
    }

    match fs::rename(staging, dest) {
        Ok(()) => {
            let _ = remove_dir_nofollow(&backup);
            if let Some(staging_parent) = staging.parent() {
                if staging_parent
                    .file_name()
                    .and_then(|name| name.to_str())
                    == Some(".staging")
                {
                    let _ = fs::remove_dir(staging_parent);
                }
            }
            Ok(())
        }
        Err(error) => {
            if backup.exists() {
                let _ = fs::rename(&backup, dest);
            }
            let _ = remove_dir_nofollow(staging);
            Err(Diagnostic::io(dest, error))
        }
    }
}

pub fn remove_dir_nofollow(path: &Path) -> Result<(), Diagnostic> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Diagnostic::io(path, error)),
    };

    if is_link(&meta) {
        return fs::remove_dir(path)
            .or_else(|_| fs::remove_file(path))
            .map_err(|error| Diagnostic::io(path, error));
    }
    if meta.is_file() {
        return fs::remove_file(path).map_err(|error| Diagnostic::io(path, error));
    }

    let entries = fs::read_dir(path).map_err(|error| Diagnostic::io(path, error))?;
    for entry in entries {
        let entry = entry.map_err(|error| Diagnostic::io(path, error))?;
        remove_dir_nofollow(&entry.path())?;
    }
    fs::remove_dir(path).map_err(|error| Diagnostic::io(path, error))
}

pub fn recover_temp_dirs(characters_root: &Path) {
    let backup_root = characters_root.join(".backup");
    if let Ok(entries) = fs::read_dir(&backup_root) {
        for entry in entries.flatten() {
            let dest = characters_root.join(entry.file_name());
            if !dest.exists() {
                let _ = fs::rename(entry.path(), dest);
            }
        }
    }
    let _ = remove_dir_nofollow(&characters_root.join(".staging"));
    let _ = remove_dir_nofollow(&backup_root);
}

fn write_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::glb::encode_glb;
    use crate::character::validate::{validate_package, ValidationContext, MANIFEST_FILE};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aside-install-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_package(root: &Path, id: &str, version: &str) -> PathBuf {
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        let glb = encode_glb(
            r#"{"asset":{"version":"2.0"},"animations":[{"name":"Idle","channels":[],"samplers":[]}]}"#,
            &[],
        );
        fs::write(dir.join("character.glb"), glb).unwrap();
        fs::write(
            dir.join(MANIFEST_FILE),
            format!(
                r#"{{"format":1,"id":"{id}","displayName":"{id}","version":"{version}","model":"character.glb","visit":["walk-on"],"animations":{{"idle":"Idle","walk":"Idle","talk":"Idle"}}}}"#
            ),
        )
        .unwrap();
        dir
    }

    #[test]
    fn copy_does_not_retain_source_and_is_independently_valid() {
        let root = unique_dir();
        let source = write_package(&root, "sleepy-robot", "0.1.0");
        let dest = root.join("installed");
        copy_package(&source, &dest).expect("copy");
        fs::remove_dir_all(&source).unwrap();
        validate_package(&dest, &ValidationContext::default()).expect("copied package");
        assert!(dest.join(MANIFEST_FILE).exists());
    }

    #[test]
    fn replace_swaps_in_the_new_copy() {
        let root = unique_dir();
        let original = write_package(&root, "sleepy-robot", "0.1.0");
        let staging = write_package(&root, "staging-sleepy", "0.2.0");
        replace_installed(&staging, &original).expect("replace");
        let manifest = fs::read_to_string(original.join(MANIFEST_FILE)).unwrap();
        assert!(manifest.contains("0.2.0"));
        assert!(!staging.exists());
    }

    #[test]
    fn recover_restores_a_backup_when_the_installed_folder_is_missing() {
        let root = unique_dir();
        let installed = write_package(&root, "sleepy-robot", "0.1.0");
        let backup = backup_path(&root, "sleepy-robot");
        fs::create_dir_all(backup.parent().unwrap()).unwrap();
        fs::rename(&installed, &backup).unwrap();
        recover_temp_dirs(&root);
        assert!(root.join("sleepy-robot").join(MANIFEST_FILE).exists());
        assert!(!root.join(".backup").exists());
    }
}
