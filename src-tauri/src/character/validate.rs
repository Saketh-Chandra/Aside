use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::glb::inspect_glb;

pub const MANIFEST_FILE: &str = "manifest.json";
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_PACKAGE_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_DOCUMENT_BYTES: u64 = 256 * 1024;
pub const MAX_PACKAGE_ID_LEN: usize = 64;
pub const PACKAGE_FORMAT: u32 = 1;
pub const PACKAGE_FORMAT_LISTS: u32 = 2;
pub const PACKAGE_FORMAT_PLAYS: u32 = 3;
pub const PACKAGE_FORMAT_REMINDERS: u32 = 4;

pub const CODE_INVALID_LAYOUT: &str = "invalid_package_layout";
pub const CODE_UNSUPPORTED_FILE: &str = "unsupported_file_type";
pub const CODE_PACKAGE_TOO_LARGE: &str = "package_too_large";
pub const CODE_MANIFEST_TOO_LARGE: &str = "manifest_too_large";
pub const CODE_MANIFEST_INVALID_JSON: &str = "manifest_invalid_json";
pub const CODE_UNSUPPORTED_FORMAT: &str = "unsupported_format";
pub const CODE_UNKNOWN_FIELD: &str = "unknown_manifest_field";
pub const CODE_INVALID_ID: &str = "invalid_package_id";
pub const CODE_INVALID_VERSION: &str = "invalid_package_version";
pub const CODE_DUPLICATE_ID: &str = "duplicate_id";
pub const CODE_RESERVED_ID: &str = "reserved_id";
pub const CODE_MODEL_MISSING: &str = "model_missing";
pub const CODE_INVALID_MODEL_PATH: &str = "invalid_model_path";
pub const CODE_INVALID_GLB: &str = "invalid_glb";
pub const CODE_EXTERNAL_ASSET: &str = "external_asset_reference";
pub const CODE_AMBIGUOUS_CLIP: &str = "ambiguous_clip_name";
pub const CODE_IDLE_CLIP_MISSING: &str = "idle_clip_missing";
pub const CODE_WALK_CLIP_MISSING: &str = "walk_clip_missing";
pub const CODE_INVALID_VISIT: &str = "invalid_visit";
pub const CODE_RELOAD_ID_MISMATCH: &str = "reload_id_mismatch";
pub const CODE_RELOAD_SAME_VERSION: &str = "reload_same_version";
pub const CODE_RELOAD_DOWNGRADE: &str = "reload_downgrade";
pub const CODE_IO_ERROR: &str = "io_error";

const DOCUMENT_NAMES: &[&str] = &[
    "LICENSE",
    "LICENSE.txt",
    "LICENSE.md",
    "NOTICE",
    "NOTICE.txt",
    "NOTICE.md",
    "ATTRIBUTION",
    "ATTRIBUTION.txt",
    "ATTRIBUTION.md",
    "README.txt",
    "README.md",
];

const MANIFEST_KEYS: &[&str] = &[
    "format",
    "id",
    "displayName",
    "version",
    "author",
    "description",
    "model",
    "visit",
    "animations",
    "plays",
    "dialogue",
    "presentation",
];
const PLAY_KEYS: &[&str] = &["talk", "walk", "idle"];
const ANIMATION_KEYS_WALK_ON: &[&str] = &["idle", "walk", "talk"];
const ANIMATION_KEYS_IN_PLACE: &[&str] = &["idle", "talk"];
const DIALOGUE_KEYS: &[&str] = &["testAppearance", "workComplete", "breakComplete", "aside"];
const DIALOGUE_KEYS_FORMAT_4: &[&str] = &[
    "testAppearance",
    "workComplete",
    "breakComplete",
    "aside",
    "water",
    "takeBreak",
];
const PRESENTATION_KEYS: &[&str] = &["rotateZDeg"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remedy: Option<String>,
}

impl Diagnostic {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
            path: None,
            field: None,
            remedy: None,
        }
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    pub fn with_remedy(mut self, remedy: impl Into<String>) -> Self {
        self.remedy = Some(remedy.into());
        self
    }

    pub fn io(path: &Path, error: impl std::fmt::Display) -> Self {
        Self::new(CODE_IO_ERROR, error.to_string()).with_path(display_path(path))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VisitVariant {
    WalkOn,
    InPlace,
}

impl VisitVariant {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "walk-on" => Some(Self::WalkOn),
            "in-place" => Some(Self::InPlace),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::WalkOn => "walk-on",
            Self::InPlace => "in-place",
        }
    }
}

pub fn lists_walk_on(visit: &[VisitVariant]) -> bool {
    visit.contains(&VisitVariant::WalkOn)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Animations {
    pub idle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub walk: Option<String>,
    pub talk: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plays {
    pub talk: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub walk: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dialogue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_appearance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_complete: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub break_complete: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aside: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_break: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Presentation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate_z_deg: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub format: u32,
    pub id: String,
    pub display_name: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub model: String,
    pub visit: Vec<VisitVariant>,
    pub animations: Animations,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plays: Option<Plays>,
    #[serde(default, skip_serializing_if = "dialogue_is_empty")]
    pub dialogue: Dialogue,
    #[serde(default, skip_serializing_if = "presentation_is_empty")]
    pub presentation: Presentation,
}

fn dialogue_is_empty(value: &Dialogue) -> bool {
    value.test_appearance.is_none()
        && value.work_complete.is_none()
        && value.break_complete.is_none()
        && value.aside.is_none()
        && value.water.is_none()
        && value.take_break.is_none()
}

fn presentation_is_empty(value: &Presentation) -> bool {
    value.rotate_z_deg.is_none()
}

#[derive(Debug, Clone)]
pub struct PackageFile {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct ValidatedPackage {
    pub manifest: Manifest,
    #[allow(dead_code)]
    pub files: Vec<PackageFile>,
    #[allow(dead_code)]
    pub warnings: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Default)]
pub struct ValidationContext {
    pub reserved_ids: HashSet<String>,
    pub occupied_ids: HashSet<String>,
    pub occupied_labels: std::collections::HashMap<String, String>,
    pub expected_id: Option<String>,
    pub installed_version: Option<Version>,
    pub confirm_version: bool,
}

pub fn validate_package(
    source: &Path,
    context: &ValidationContext,
) -> Result<ValidatedPackage, Vec<Diagnostic>> {
    let files = match enumerate_package(source) {
        Ok(files) => files,
        Err(diagnostics) => return Err(diagnostics),
    };

    let manifest_file = match files.iter().find(|file| file.name == MANIFEST_FILE) {
        Some(file) => file,
        None => {
            return Err(vec![Diagnostic::new(
                CODE_INVALID_LAYOUT,
                "A Character Package must contain manifest.json.",
            )
            .with_path(MANIFEST_FILE)
            .with_remedy(
                "Add a Manifest named manifest.json in the Package folder.",
            )]);
        }
    };

    if manifest_file.size > MAX_MANIFEST_BYTES {
        return Err(vec![Diagnostic::new(
            CODE_MANIFEST_TOO_LARGE,
            format!(
                "manifest.json is {} bytes; the limit is {MAX_MANIFEST_BYTES} bytes.",
                manifest_file.size
            ),
        )
        .with_path(MANIFEST_FILE)]);
    }

    let manifest_bytes = match read_nofollow(&manifest_file.path) {
        Ok(bytes) => bytes,
        Err(diagnostic) => return Err(vec![diagnostic]),
    };
    if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(vec![Diagnostic::new(
            CODE_MANIFEST_TOO_LARGE,
            format!(
                "manifest.json is {} bytes; the limit is {MAX_MANIFEST_BYTES} bytes.",
                manifest_bytes.len()
            ),
        )
        .with_path(MANIFEST_FILE)]);
    }

    let manifest = match parse_manifest(&manifest_bytes) {
        Ok(manifest) => manifest,
        Err(diagnostics) => return Err(diagnostics),
    };

    let mut diagnostics = Vec::new();
    apply_identity_rules(&manifest, context, &mut diagnostics);

    let glb_files: Vec<_> = files
        .iter()
        .filter(|file| file.name.to_ascii_lowercase().ends_with(".glb"))
        .collect();
    if glb_files.len() != 1 {
        diagnostics.push(
            Diagnostic::new(
                CODE_INVALID_LAYOUT,
                "A Character Package must contain exactly one .glb model.",
            )
            .with_remedy("Keep a single self-contained GLB named in the Manifest model field."),
        );
    } else if glb_files[0].name != manifest.model {
        diagnostics.push(
            Diagnostic::new(
                CODE_MODEL_MISSING,
                format!(
                    "The Manifest model \"{}\" does not match the Package GLB \"{}\".",
                    manifest.model, glb_files[0].name
                ),
            )
            .with_field("model")
            .with_path(&glb_files[0].name),
        );
    } else {
        match read_nofollow(&glb_files[0].path) {
            Ok(bytes) => match inspect_glb(&bytes, &manifest.animations.idle) {
                Err(mut glb_errors) => {
                    for error in glb_errors.drain(..) {
                        diagnostics.push(error.with_path(glb_files[0].name.clone()));
                    }
                }
                Ok(clip_names) => {
                    if lists_walk_on(&manifest.visit) {
                        let walk = manifest
                            .animations
                            .walk
                            .as_deref()
                            .expect("walk-on requires a walk mapping");
                        if !clip_names.iter().any(|name| name == walk) {
                            diagnostics.push(
                                    Diagnostic::new(
                                        CODE_WALK_CLIP_MISSING,
                                        format!(
                                            "The walk Clip \"{walk}\" is not in the model."
                                        ),
                                    )
                                    .with_field("animations.walk")
                                    .with_path(glb_files[0].name.clone())
                                    .with_remedy("Map walk to an animation name that exists in the GLB, or list in-place instead of walk-on."),
                                );
                        }
                    }
                }
            },
            Err(diagnostic) => diagnostics.push(diagnostic),
        }
    }

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    let mut warnings = Vec::new();
    if let Some(expected) = context.expected_id.as_deref() {
        version_warnings(&manifest, expected, context, &mut warnings);
        if !warnings.is_empty() && !context.confirm_version {
            return Err(warnings);
        }
    }

    Ok(ValidatedPackage {
        manifest,
        files,
        warnings,
    })
}

pub fn enumerate_package(source: &Path) -> Result<Vec<PackageFile>, Vec<Diagnostic>> {
    let meta = match fs::symlink_metadata(source) {
        Ok(meta) => meta,
        Err(error) => return Err(vec![Diagnostic::io(source, error)]),
    };
    if is_link(&meta) {
        return Err(vec![layout(
            source,
            "The Character Package path is a link. Import never follows links.",
        )]);
    }
    if !meta.is_dir() {
        return Err(vec![layout(
            source,
            "Import a folder that contains manifest.json and one GLB.",
        )]);
    }

    let entries = match fs::read_dir(source) {
        Ok(entries) => entries,
        Err(error) => return Err(vec![Diagnostic::io(source, error)]),
    };

    let mut files = Vec::new();
    let mut diagnostics = Vec::new();
    let mut total_bytes: u64 = 0;

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                diagnostics.push(Diagnostic::io(source, error));
                continue;
            }
        };
        let path = entry.path();
        let name = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(_) => {
                diagnostics.push(
                    Diagnostic::new(
                        CODE_UNSUPPORTED_FILE,
                        "A Package file name is not valid UTF-8.",
                    )
                    .with_path(display_path(&path)),
                );
                continue;
            }
        };
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(error) => {
                diagnostics.push(Diagnostic::io(&path, error));
                continue;
            }
        };

        if is_link(&meta) {
            diagnostics.push(layout(
                &path,
                "Links are not allowed in a Character Package.",
            ));
            continue;
        }
        if is_hidden(&path, &meta) {
            diagnostics.push(layout(
                &path,
                "Hidden files are not allowed in a Character Package.",
            ));
            continue;
        }
        if meta.is_dir() {
            diagnostics.push(layout(
                &path,
                "Subdirectories are not allowed. Format 1 Packages are flat.",
            ));
            continue;
        }

        if !is_allowlisted(&name) {
            diagnostics.push(
                Diagnostic::new(
                    CODE_UNSUPPORTED_FILE,
                    format!("\"{name}\" is not an allowed Package file."),
                )
                .with_path(name.clone())
                .with_remedy("Keep only manifest.json, one .glb, and optional LICENSE, NOTICE, ATTRIBUTION, or README text files."),
            );
            continue;
        }

        let size = meta.len();
        if is_document_name(&name) && size > MAX_DOCUMENT_BYTES {
            diagnostics.push(
                Diagnostic::new(
                    CODE_PACKAGE_TOO_LARGE,
                    format!("\"{name}\" is {size} bytes; supporting documents may be at most {MAX_DOCUMENT_BYTES} bytes."),
                )
                .with_path(name.clone()),
            );
            continue;
        }
        if name == MANIFEST_FILE && size > MAX_MANIFEST_BYTES {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_TOO_LARGE,
                    format!(
                        "manifest.json is {size} bytes; the limit is {MAX_MANIFEST_BYTES} bytes."
                    ),
                )
                .with_path(MANIFEST_FILE),
            );
        }

        total_bytes = total_bytes.saturating_add(size);
        if total_bytes > MAX_PACKAGE_BYTES {
            diagnostics.push(
                Diagnostic::new(
                    CODE_PACKAGE_TOO_LARGE,
                    format!("The Character Package is larger than {MAX_PACKAGE_BYTES} bytes."),
                )
                .with_remedy(
                    "Reduce the GLB or supporting documents so the folder is at most 128 MiB.",
                ),
            );
            continue;
        }

        files.push(PackageFile { name, path, size });
    }

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    Ok(files)
}

pub fn read_nofollow(path: &Path) -> Result<Vec<u8>, Diagnostic> {
    let meta = fs::symlink_metadata(path).map_err(|error| Diagnostic::io(path, error))?;
    if is_link(&meta) {
        return Err(layout(
            path,
            "Links are not allowed in a Character Package.",
        ));
    }
    if meta.len() > MAX_PACKAGE_BYTES {
        return Err(Diagnostic::new(
            CODE_PACKAGE_TOO_LARGE,
            format!(
                "\"{}\" is larger than {MAX_PACKAGE_BYTES} bytes.",
                display_path(path)
            ),
        )
        .with_path(display_path(path)));
    }
    fs::read(path).map_err(|error| Diagnostic::io(path, error))
}

pub fn is_package_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > MAX_PACKAGE_ID_LEN {
        return false;
    }
    let mut start = 0;
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'-' {
            if index == start || index + 1 == bytes.len() {
                return false;
            }
            start = index + 1;
            continue;
        }
        if !byte.is_ascii_lowercase() && !byte.is_ascii_digit() {
            return false;
        }
    }
    true
}

pub fn is_safe_model_name(value: &str) -> bool {
    if value.is_empty()
        || value.contains("..")
        || value.contains('/')
        || value.contains('\\')
        || value.contains(':')
        || value.starts_with('.')
    {
        return false;
    }
    Path::new(value).file_name().and_then(|name| name.to_str()) == Some(value)
        && value.to_ascii_lowercase().ends_with(".glb")
}

pub fn is_link(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink() || is_reparse_point(meta)
}

#[cfg(windows)]
fn is_reparse_point(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

pub fn is_hidden(path: &Path, meta: &fs::Metadata) -> bool {
    if file_name_hidden(path) {
        return true;
    }
    hidden_attribute(meta)
}

fn file_name_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.starts_with('.'))
        .unwrap_or(false)
}

#[cfg(windows)]
fn hidden_attribute(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0
}

#[cfg(not(windows))]
fn hidden_attribute(_meta: &fs::Metadata) -> bool {
    false
}

fn is_allowlisted(name: &str) -> bool {
    name == MANIFEST_FILE || name.to_ascii_lowercase().ends_with(".glb") || is_document_name(name)
}

fn is_document_name(name: &str) -> bool {
    DOCUMENT_NAMES.contains(&name)
}

fn layout(path: &Path, message: &str) -> Diagnostic {
    Diagnostic::new(CODE_INVALID_LAYOUT, message).with_path(display_path(path))
}

pub fn display_path(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(ToString::to_string)
        .unwrap_or_else(|| path.display().to_string())
}

fn parse_manifest(bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>> {
    let text = std::str::from_utf8(strip_bom(bytes)).map_err(|_| {
        vec![Diagnostic::new(
            CODE_MANIFEST_INVALID_JSON,
            "manifest.json must be UTF-8 JSON.",
        )
        .with_path(MANIFEST_FILE)]
    })?;
    let value: Value = serde_json::from_str(text).map_err(|error| {
        vec![Diagnostic::new(
            CODE_MANIFEST_INVALID_JSON,
            format!("manifest.json is not valid JSON: {error}"),
        )
        .with_path(MANIFEST_FILE)]
    })?;
    parse_manifest_value(&value)
}

fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)
}

fn parse_manifest_value(value: &Value) -> Result<Manifest, Vec<Diagnostic>> {
    let Some(object) = value.as_object() else {
        return Err(vec![Diagnostic::new(
            CODE_MANIFEST_INVALID_JSON,
            "manifest.json must be a JSON object.",
        )
        .with_path(MANIFEST_FILE)]);
    };

    let mut diagnostics = Vec::new();
    reject_unknown_keys(object, MANIFEST_KEYS, None, &mut diagnostics);

    let mut format_number = PACKAGE_FORMAT;
    let format_ok = match object.get("format") {
        None => {
            diagnostics.push(
                Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "Manifest format is required.")
                    .with_field("format"),
            );
            false
        }
        Some(Value::Number(number)) if matches!(number.as_u64(), Some(1 | 2 | 3 | 4)) => {
            format_number = number.as_u64().unwrap_or(1) as u32;
            true
        }
        Some(Value::Number(number)) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_UNSUPPORTED_FORMAT,
                    format!(
                        "Manifest format {number} is not supported. Aside reads format 1, format 2, format 3, and format 4."
                    ),
                )
                .with_field("format")
                .with_remedy("Use format 1, format 2 when a Dialogue key holds a list, format 3 when the Package records Play counts, or format 4 when the Package has water or take-a-break lines."),
            );
            false
        }
        Some(_) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    "Manifest format must be the integer 1, 2, 3, or 4.",
                )
                .with_field("format"),
            );
            false
        }
    };

    let id = required_string(object, "id", &mut diagnostics);
    if let Some(id) = id.as_deref() {
        if !is_package_id(id) {
            diagnostics.push(
                Diagnostic::new(
                    CODE_INVALID_ID,
                    "Package ID must be a lowercase ASCII slug of 1–64 characters (letters, digits, and hyphens).",
                )
                .with_field("id")
                .with_remedy("Use an ID like sleepy-robot. Do not use spaces, uppercase, or underscores."),
            );
        }
    }

    let display_name = required_string(object, "displayName", &mut diagnostics);
    let version = required_string(object, "version", &mut diagnostics);
    if let Some(version) = version.as_deref() {
        if Version::parse(version).is_err() {
            diagnostics.push(
                Diagnostic::new(
                    CODE_INVALID_VERSION,
                    "Package version must be a Semantic Versioning 2.0.0 identifier such as 0.1.0.",
                )
                .with_field("version"),
            );
        }
    }

    let author = optional_nonempty(object, "author", &mut diagnostics);
    let description = optional_nonempty(object, "description", &mut diagnostics);
    let model = required_string(object, "model", &mut diagnostics);
    if let Some(model) = model.as_deref() {
        if !is_safe_model_name(model) {
            diagnostics.push(
                Diagnostic::new(
                    CODE_INVALID_MODEL_PATH,
                    "The model must be a leaf filename ending in .glb, with no path separators.",
                )
                .with_field("model"),
            );
        }
    }

    let visit = if format_ok {
        parse_visit(object.get("visit"), &mut diagnostics)
    } else {
        None
    };
    let animations = parse_animations(
        object.get("animations"),
        visit.as_ref().map(|variants| lists_walk_on(variants)),
        &mut diagnostics,
    );
    let plays = parse_plays(
        object.get("plays"),
        if format_ok { format_number } else { 0 },
        visit.as_ref().map(|variants| lists_walk_on(variants)),
        &mut diagnostics,
    );
    let dialogue = parse_dialogue(object.get("dialogue"), format_number, &mut diagnostics);
    let presentation = parse_presentation(object.get("presentation"), &mut diagnostics);

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    Ok(Manifest {
        format: format_number,
        id: id.expect("id"),
        display_name: display_name.expect("displayName"),
        version: version.expect("version"),
        author,
        description,
        model: model.expect("model"),
        visit: visit.expect("visit"),
        animations: animations.expect("animations"),
        plays,
        dialogue,
        presentation,
    })
}

fn parse_visit(
    value: Option<&Value>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Vec<VisitVariant>> {
    let Some(value) = value else {
        diagnostics.push(
            Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "visit is required.")
                .with_field("visit")
                .with_remedy("List the visit Scene variants this Character can perform: walk-on, in-place, or both."),
        );
        return None;
    };
    let Some(items) = value.as_array() else {
        diagnostics.push(
            Diagnostic::new(
                CODE_INVALID_VISIT,
                "visit must be an array of Scene variants.",
            )
            .with_field("visit")
            .with_remedy("Use [\"walk-on\"], [\"in-place\"], or both."),
        );
        return None;
    };
    if items.is_empty() {
        diagnostics.push(
            Diagnostic::new(
                CODE_INVALID_VISIT,
                "visit must list at least one Scene variant.",
            )
            .with_field("visit")
            .with_remedy("Use [\"walk-on\"], [\"in-place\"], or both."),
        );
        return None;
    }

    let mut variants = Vec::new();
    let mut seen = HashSet::new();
    let before = diagnostics.len();
    for (index, item) in items.iter().enumerate() {
        let field = format!("visit[{index}]");
        let Some(name) = item.as_str() else {
            diagnostics.push(
                Diagnostic::new(CODE_INVALID_VISIT, format!("{field} must be a string."))
                    .with_field(field),
            );
            continue;
        };
        let Some(variant) = VisitVariant::parse(name) else {
            diagnostics.push(
                Diagnostic::new(
                    CODE_INVALID_VISIT,
                    format!("Unknown visit Scene variant \"{name}\"."),
                )
                .with_field(field)
                .with_remedy("Use walk-on or in-place."),
            );
            continue;
        };
        if !seen.insert(variant) {
            diagnostics.push(
                Diagnostic::new(
                    CODE_INVALID_VISIT,
                    format!("visit lists \"{}\" more than once.", variant.as_str()),
                )
                .with_field(field),
            );
            continue;
        }
        variants.push(variant);
    }
    if diagnostics.len() != before {
        return None;
    }
    Some(variants)
}

fn parse_animations(
    value: Option<&Value>,
    lists_walk_on: Option<bool>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Animations> {
    let Some(value) = value else {
        diagnostics.push(
            Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "animations is required.")
                .with_field("animations"),
        );
        return None;
    };
    let Some(object) = value.as_object() else {
        diagnostics.push(
            Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "animations must be an object.")
                .with_field("animations"),
        );
        return None;
    };
    let allowed = match lists_walk_on {
        Some(true) => ANIMATION_KEYS_WALK_ON,
        Some(false) => ANIMATION_KEYS_IN_PLACE,
        None => ANIMATION_KEYS_WALK_ON,
    };
    reject_unknown_keys(object, allowed, Some("animations"), diagnostics);
    let idle = required_nested_string(object, "animations", "idle", diagnostics);
    let talk = required_nested_string(object, "animations", "talk", diagnostics);
    let walk = if lists_walk_on == Some(true) {
        required_nested_string(object, "animations", "walk", diagnostics)
    } else {
        None
    };
    Some(Animations {
        idle: idle?,
        walk,
        talk: talk?,
    })
}

fn parse_plays(
    value: Option<&Value>,
    format: u32,
    walk_on: Option<bool>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Plays> {
    if format != PACKAGE_FORMAT_PLAYS && format != PACKAGE_FORMAT_REMINDERS {
        if value.is_some() {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    "Play counts are format 3. Format 1 and format 2 mean one entrance Play, one talk Play, and no idle hold.",
                )
                .with_field("plays"),
            );
        }
        return None;
    }

    let Some(value) = value else {
        diagnostics.push(
            Diagnostic::new(
                CODE_MANIFEST_INVALID_JSON,
                if format == PACKAGE_FORMAT_REMINDERS {
                    "Format 4 records Play counts."
                } else {
                    "Format 3 records Play counts."
                },
            )
            .with_field("plays"),
        );
        return None;
    };
    let Some(object) = value.as_object() else {
        diagnostics.push(
            Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "plays must be an object.")
                .with_field("plays"),
        );
        return None;
    };
    reject_unknown_keys(object, PLAY_KEYS, Some("plays"), diagnostics);

    let talk = match object.get("talk") {
        Some(value) => play_count(value, "plays.talk", diagnostics),
        None => {
            diagnostics.push(
                Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "plays.talk is required.")
                    .with_field("plays.talk"),
            );
            None
        }
    };
    let walk = match walk_on {
        Some(true) => match object.get("walk") {
            Some(value) => play_count(value, "plays.walk", diagnostics),
            None => {
                diagnostics.push(
                    Diagnostic::new(
                        CODE_MANIFEST_INVALID_JSON,
                        "walk is required when visit lists walk-on.",
                    )
                    .with_field("plays.walk"),
                );
                None
            }
        },
        Some(false) => {
            if object.contains_key("walk") {
                diagnostics.push(
                    Diagnostic::new(
                        CODE_MANIFEST_INVALID_JSON,
                        "walk is only allowed when visit lists walk-on.",
                    )
                    .with_field("plays.walk"),
                );
            }
            None
        }
        None => None,
    };
    let idle = object
        .get("idle")
        .and_then(|value| play_count(value, "plays.idle", diagnostics));

    Some(Plays {
        talk: talk.unwrap_or(1),
        walk,
        idle,
    })
}

fn play_count(value: &Value, field: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<u32> {
    match value.as_u64() {
        Some(0) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    "Zero is not a count. A Play count is a whole number of at least 1.",
                )
                .with_field(field),
            );
            None
        }
        Some(number) if number <= u32::MAX as u64 => Some(number as u32),
        _ => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    "A Play count is a whole number of at least 1.",
                )
                .with_field(field),
            );
            None
        }
    }
}

fn parse_dialogue(
    value: Option<&Value>,
    format: u32,
    diagnostics: &mut Vec<Diagnostic>,
) -> Dialogue {
    let Some(value) = value else {
        return Dialogue::default();
    };
    let Some(object) = value.as_object() else {
        diagnostics.push(
            Diagnostic::new(CODE_MANIFEST_INVALID_JSON, "dialogue must be an object.")
                .with_field("dialogue"),
        );
        return Dialogue::default();
    };
    let keys = if format == PACKAGE_FORMAT_REMINDERS {
        DIALOGUE_KEYS_FORMAT_4
    } else {
        DIALOGUE_KEYS
    };
    reject_unknown_keys(object, keys, Some("dialogue"), diagnostics);
    Dialogue {
        test_appearance: parse_dialogue_key(object, "testAppearance", format, false, diagnostics),
        work_complete: parse_dialogue_key(object, "workComplete", format, true, diagnostics),
        break_complete: parse_dialogue_key(object, "breakComplete", format, false, diagnostics),
        aside: parse_dialogue_key(object, "aside", format, false, diagnostics),
        water: parse_dialogue_key(object, "water", format, false, diagnostics),
        take_break: parse_dialogue_key(object, "takeBreak", format, false, diagnostics),
    }
}

fn parse_dialogue_key(
    object: &serde_json::Map<String, Value>,
    key: &str,
    format: u32,
    allow_long_work: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let Some(value) = object.get(key) else {
        return None;
    };
    let field = format!("dialogue.{key}");
    if format == PACKAGE_FORMAT_LISTS
        || format == PACKAGE_FORMAT_PLAYS
        || format == PACKAGE_FORMAT_REMINDERS
    {
        return parse_dialogue_list(value, &field, allow_long_work, diagnostics);
    }
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::String(_) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{field} must not be empty."),
                )
                .with_field(field),
            );
            None
        }
        _ => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{field} must be one sentence. A list of sentences is format 2."),
                )
                .with_field(field),
            );
            None
        }
    }
}

fn parse_dialogue_list(
    value: &Value,
    field: &str,
    allow_long_work: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    match value {
        Value::Array(items) => first_sentence(items, field, diagnostics),
        Value::Object(object) => {
            const ALLOWED: &[&str] = &["lines", "longWork"];
            reject_unknown_keys(object, ALLOWED, Some(field), diagnostics);
            if object.contains_key("longWork") && !allow_long_work {
                diagnostics.push(
                    Diagnostic::new(
                        CODE_MANIFEST_INVALID_JSON,
                        "Long Work is a Tag on workComplete only.",
                    )
                    .with_field(format!("{field}.longWork")),
                );
            }
            if let Some(long_work) = object.get("longWork") {
                match long_work {
                    Value::Array(items) => {
                        let _ = first_sentence(items, &format!("{field}.longWork"), diagnostics);
                    }
                    _ => diagnostics.push(
                        Diagnostic::new(
                            CODE_MANIFEST_INVALID_JSON,
                            format!("{field}.longWork must be a list of sentences."),
                        )
                        .with_field(format!("{field}.longWork")),
                    ),
                }
            }
            match object.get("lines") {
                Some(Value::Array(items)) => {
                    first_sentence(items, &format!("{field}.lines"), diagnostics)
                }
                _ => {
                    diagnostics.push(
                        Diagnostic::new(
                            CODE_MANIFEST_INVALID_JSON,
                            format!("{field}.lines must be a list of sentences."),
                        )
                        .with_field(format!("{field}.lines")),
                    );
                    None
                }
            }
        }
        _ => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{field} must be a list of sentences."),
                )
                .with_field(field),
            );
            None
        }
    }
}

fn first_sentence(
    items: &[Value],
    field: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    if items.is_empty() {
        diagnostics.push(
            Diagnostic::new(
                CODE_MANIFEST_INVALID_JSON,
                format!("{field} needs at least one sentence."),
            )
            .with_field(field),
        );
        return None;
    }
    let mut first = None;
    for (index, item) in items.iter().enumerate() {
        match item {
            Value::String(text) if !text.trim().is_empty() => {
                if first.is_none() {
                    first = Some(text.clone());
                }
            }
            _ => diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{field}[{index}] must be a sentence."),
                )
                .with_field(format!("{field}[{index}]")),
            ),
        }
    }
    first
}

fn parse_presentation(value: Option<&Value>, diagnostics: &mut Vec<Diagnostic>) -> Presentation {
    let Some(value) = value else {
        return Presentation::default();
    };
    let Some(object) = value.as_object() else {
        diagnostics.push(
            Diagnostic::new(
                CODE_MANIFEST_INVALID_JSON,
                "presentation must be an object.",
            )
            .with_field("presentation"),
        );
        return Presentation::default();
    };
    reject_unknown_keys(object, PRESENTATION_KEYS, Some("presentation"), diagnostics);
    let rotate_z_deg = match object.get("rotateZDeg") {
        None => None,
        Some(Value::Number(number)) => match number.as_f64() {
            Some(value) if value.is_finite() => Some(value),
            _ => {
                diagnostics.push(
                    Diagnostic::new(
                        CODE_MANIFEST_INVALID_JSON,
                        "presentation.rotateZDeg must be a finite number.",
                    )
                    .with_field("presentation.rotateZDeg"),
                );
                None
            }
        },
        Some(_) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    "presentation.rotateZDeg must be a finite number.",
                )
                .with_field("presentation.rotateZDeg"),
            );
            None
        }
    };
    Presentation { rotate_z_deg }
}

fn reject_unknown_keys(
    object: &serde_json::Map<String, Value>,
    allowed: &[&str],
    prefix: Option<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for key in object.keys() {
        if !allowed.contains(&key.as_str()) {
            let field = match prefix {
                Some(prefix) => format!("{prefix}.{key}"),
                None => key.clone(),
            };
            diagnostics.push(
                Diagnostic::new(
                    CODE_UNKNOWN_FIELD,
                    format!("Unknown Manifest field \"{field}\"."),
                )
                .with_field(field)
                .with_remedy("Remove the field. New fields require a new Manifest Format."),
            );
        }
    }
}

fn required_string(
    object: &serde_json::Map<String, Value>,
    key: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    match object.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => Some(value.clone()),
        Some(Value::String(_)) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{key} must not be empty."),
                )
                .with_field(key),
            );
            None
        }
        Some(_) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{key} must be a string."),
                )
                .with_field(key),
            );
            None
        }
        None => {
            diagnostics.push(
                Diagnostic::new(CODE_MANIFEST_INVALID_JSON, format!("{key} is required."))
                    .with_field(key),
            );
            None
        }
    }
}

fn optional_nonempty(
    object: &serde_json::Map<String, Value>,
    key: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    match object.get(key) {
        None => None,
        Some(Value::String(value)) if !value.trim().is_empty() => Some(value.clone()),
        Some(Value::String(_)) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{key} must not be empty."),
                )
                .with_field(key),
            );
            None
        }
        Some(_) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{key} must be a string."),
                )
                .with_field(key),
            );
            None
        }
    }
}

fn required_nested_string(
    object: &serde_json::Map<String, Value>,
    parent: &str,
    key: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let field = format!("{parent}.{key}");
    match object.get(key) {
        Some(Value::String(value)) if !value.is_empty() => Some(value.clone()),
        Some(Value::String(_)) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{field} must not be empty."),
                )
                .with_field(field),
            );
            None
        }
        Some(_) => {
            diagnostics.push(
                Diagnostic::new(
                    CODE_MANIFEST_INVALID_JSON,
                    format!("{field} must be a string."),
                )
                .with_field(field),
            );
            None
        }
        None => {
            diagnostics.push(
                Diagnostic::new(CODE_MANIFEST_INVALID_JSON, format!("{field} is required."))
                    .with_field(field),
            );
            None
        }
    }
}

fn apply_identity_rules(
    manifest: &Manifest,
    context: &ValidationContext,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(expected) = context.expected_id.as_deref() {
        if manifest.id != expected {
            diagnostics.push(
                Diagnostic::new(
                    CODE_RELOAD_ID_MISMATCH,
                    format!(
                        "Reload requires Package ID \"{expected}\", but this folder is \"{}\".",
                        manifest.id
                    ),
                )
                .with_field("id")
                .with_remedy(
                    "Choose the folder for this Character, or Import it as a new Character.",
                ),
            );
            return;
        }
    }

    if context.reserved_ids.contains(&manifest.id) && context.expected_id.is_none() {
        diagnostics.push(
            Diagnostic::new(
                CODE_RESERVED_ID,
                format!("\"{}\" is reserved and cannot be imported.", manifest.id),
            )
            .with_field("id")
            .with_remedy("Choose a different Package ID."),
        );
        return;
    }

    if context.expected_id.is_none() && context.occupied_ids.contains(&manifest.id) {
        let label = context
            .occupied_labels
            .get(&manifest.id)
            .cloned()
            .unwrap_or_else(|| manifest.id.clone());
        diagnostics.push(
            Diagnostic::new(
                CODE_DUPLICATE_ID,
                format!(
                    "A Character with ID \"{}\" ({label}) is already installed.",
                    manifest.id
                ),
            )
            .with_field("id")
            .with_remedy("Use Reload to replace it, Remove it first, or change the Package ID."),
        );
    }
}

fn version_warnings(
    manifest: &Manifest,
    expected: &str,
    context: &ValidationContext,
    warnings: &mut Vec<Diagnostic>,
) {
    let Ok(new_version) = Version::parse(&manifest.version) else {
        return;
    };
    let Some(installed) = context.installed_version.as_ref() else {
        return;
    };
    if new_version == *installed {
        warnings.push(
            Diagnostic::new(
                CODE_RELOAD_SAME_VERSION,
                format!(
                    "This Character Package is the same version ({new_version}) as the installed copy of \"{expected}\"."
                ),
            )
            .with_field("version")
            .with_remedy("Replace anyway only if you intend to overwrite the installed copy."),
        );
    } else if new_version < *installed {
        warnings.push(
            Diagnostic::new(
                CODE_RELOAD_DOWNGRADE,
                format!(
                    "This Character Package ({new_version}) is older than the installed copy ({installed})."
                ),
            )
            .with_field("version")
            .with_remedy("Replace anyway only if you intend to downgrade this Character."),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::glb::encode_glb;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aside-pkg-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn idle_glb() -> Vec<u8> {
        encode_glb(
            r#"{"asset":{"version":"2.0"},"animations":[{"name":"Idle","channels":[],"samplers":[]}]}"#,
            &[],
        )
    }

    fn write_package(id: &str, version: &str) -> PathBuf {
        write_visit_package(
            id,
            version,
            r#"["walk-on"]"#,
            r#"{ "idle": "Idle", "walk": "Idle", "talk": "Idle" }"#,
            &idle_glb(),
        )
    }

    fn write_visit_package(
        id: &str,
        version: &str,
        visit: &str,
        animations: &str,
        glb: &[u8],
    ) -> PathBuf {
        let dir = unique_dir().join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), glb).unwrap();
        fs::write(
            dir.join(MANIFEST_FILE),
            format!(
                r#"{{
                    "format": 1,
                    "id": "{id}",
                    "displayName": "Test {id}",
                    "version": "{version}",
                    "model": "character.glb",
                    "visit": {visit},
                    "animations": {animations}
                }}"#
            ),
        )
        .unwrap();
        dir
    }

    fn empty_context() -> ValidationContext {
        ValidationContext::default()
    }

    #[test]
    fn accepts_a_minimal_valid_package() {
        let dir = write_package("sleepy-robot", "0.1.0");
        let validated = validate_package(&dir, &empty_context()).expect("valid");
        assert_eq!(validated.manifest.id, "sleepy-robot");
        assert_eq!(validated.manifest.version, "0.1.0");
        assert_eq!(validated.manifest.visit, vec![VisitVariant::WalkOn]);
        assert_eq!(validated.manifest.animations.walk.as_deref(), Some("Idle"));
        assert!(validated.warnings.is_empty());
    }

    #[test]
    fn walk_on_requires_the_walk_clip() {
        let dir = write_visit_package(
            "walker",
            "1.0.0",
            r#"["walk-on"]"#,
            r#"{ "idle": "Idle", "walk": "Walk", "talk": "Talk" }"#,
            &idle_glb(),
        );
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_WALK_CLIP_MISSING));
    }

    #[test]
    fn in_place_does_not_need_a_walk_clip() {
        let dir = write_visit_package(
            "still-bot",
            "1.0.0",
            r#"["in-place"]"#,
            r#"{ "idle": "Idle", "talk": "Talk" }"#,
            &idle_glb(),
        );
        let validated = validate_package(&dir, &empty_context()).expect("in-place");
        assert_eq!(validated.manifest.visit, vec![VisitVariant::InPlace]);
        assert!(validated.manifest.animations.walk.is_none());
    }

    #[test]
    fn prefers_walk_on_when_both_are_listed() {
        let dir = write_visit_package(
            "both-bot",
            "1.0.0",
            r#"["in-place", "walk-on"]"#,
            r#"{ "idle": "Idle", "walk": "Idle", "talk": "Talk" }"#,
            &idle_glb(),
        );
        let validated = validate_package(&dir, &empty_context()).expect("both");
        assert!(lists_walk_on(&validated.manifest.visit));
    }

    #[test]
    fn rejects_subdirectory() {
        let dir = write_package("nested-bot", "0.1.0");
        fs::create_dir_all(dir.join("extra")).unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_INVALID_LAYOUT));
    }

    #[test]
    fn rejects_unknown_file() {
        let dir = write_package("extra-file", "0.1.0");
        fs::write(dir.join("notes.bin"), b"nope").unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_UNSUPPORTED_FILE));
    }

    #[test]
    fn rejects_dotfile() {
        let dir = write_package("hidden-bot", "0.1.0");
        fs::write(dir.join(".gitignore"), b"x").unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_INVALID_LAYOUT));
    }

    #[test]
    fn rejects_invalid_json() {
        let dir = unique_dir().join("bad-json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), idle_glb()).unwrap();
        fs::write(dir.join(MANIFEST_FILE), "{nope").unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_MANIFEST_INVALID_JSON));
    }

    #[test]
    fn rejects_unknown_manifest_field() {
        let dir = unique_dir().join("extra-field");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), idle_glb()).unwrap();
        fs::write(
            dir.join(MANIFEST_FILE),
            r#"{
                "format": 1,
                "id": "extra-field",
                "displayName": "Extra",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["walk-on"],
                "animations": { "idle": "Idle", "walk": "Idle", "talk": "Idle" },
                "capability": true
            }"#,
        )
        .unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error
            .iter()
            .any(|d| d.code == CODE_UNKNOWN_FIELD && d.field.as_deref() == Some("capability")));
    }

    #[test]
    fn rejects_unsupported_format() {
        let dir = unique_dir().join("legacy");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), idle_glb()).unwrap();
        fs::write(
            dir.join(MANIFEST_FILE),
            r#"{
                "format": 0,
                "id": "legacy",
                "displayName": "Legacy",
                "version": "0.1.0",
                "model": "character.glb",
                "animations": { "idle": "Idle", "walk": "Idle", "talk": "Idle" }
            }"#,
        )
        .unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_UNSUPPORTED_FORMAT));
    }

    #[test]
    fn rejects_empty_visit() {
        let dir = write_visit_package(
            "empty-visit",
            "0.1.0",
            "[]",
            r#"{ "idle": "Idle", "talk": "Idle" }"#,
            &idle_glb(),
        );
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_INVALID_VISIT));
    }

    #[test]
    fn rejects_walk_mapping_on_in_place_only() {
        let dir = write_visit_package(
            "still-walk",
            "0.1.0",
            r#"["in-place"]"#,
            r#"{ "idle": "Idle", "walk": "Idle", "talk": "Idle" }"#,
            &idle_glb(),
        );
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(
            error
                .iter()
                .any(|d| d.code == CODE_UNKNOWN_FIELD
                    && d.field.as_deref() == Some("animations.walk"))
        );
    }

    #[test]
    fn rejects_invalid_and_reserved_ids() {
        let dir = write_package("Not_Valid", "0.1.0");
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_INVALID_ID));

        let fox = write_package("fox", "0.1.0");
        let mut context = empty_context();
        context.reserved_ids.insert("fox".into());
        let error = validate_package(&fox, &context).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_RESERVED_ID));
    }

    #[test]
    fn rejects_duplicate_id() {
        let dir = write_package("sleepy-robot", "0.1.0");
        let mut context = empty_context();
        context.occupied_ids.insert("sleepy-robot".into());
        context
            .occupied_labels
            .insert("sleepy-robot".into(), "Sleepy Robot (disabled)".into());
        let error = validate_package(&dir, &context).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_DUPLICATE_ID));
        assert!(
            error[0].message.contains("disabled")
                || error.iter().any(|d| d.remedy.as_ref().is_some())
        );
    }

    #[test]
    fn rejects_invalid_version_and_model_path() {
        let dir = unique_dir().join("bad-ver");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), idle_glb()).unwrap();
        fs::write(
            dir.join(MANIFEST_FILE),
            r#"{
                "format": 1,
                "id": "bad-ver",
                "displayName": "Bad",
                "version": "1",
                "model": "../escape.glb",
                "visit": ["walk-on"],
                "animations": { "idle": "Idle", "walk": "Idle", "talk": "Idle" }
            }"#,
        )
        .unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_INVALID_VERSION));
        assert!(error.iter().any(|d| d.code == CODE_INVALID_MODEL_PATH));
    }

    #[test]
    fn reload_requires_the_same_id() {
        let dir = write_package("other-bot", "0.2.0");
        let mut context = empty_context();
        context.expected_id = Some("sleepy-robot".into());
        let error = validate_package(&dir, &context).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_RELOAD_ID_MISMATCH));
    }

    #[test]
    fn reload_same_version_and_downgrade_require_confirmation() {
        let same = write_package("sleepy-robot", "1.0.0");
        let mut context = empty_context();
        context.expected_id = Some("sleepy-robot".into());
        context.installed_version = Some(Version::parse("1.0.0").unwrap());
        let error = validate_package(&same, &context).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_RELOAD_SAME_VERSION));

        context.confirm_version = true;
        validate_package(&same, &context).expect("confirmed same version");

        let older = write_package("sleepy-robot", "0.9.0");
        context.confirm_version = false;
        let error = validate_package(&older, &context).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_RELOAD_DOWNGRADE));
    }

    #[test]
    fn reload_newer_version_proceeds() {
        let dir = write_package("sleepy-robot", "1.1.0");
        let mut context = empty_context();
        context.expected_id = Some("sleepy-robot".into());
        context.installed_version = Some(Version::parse("1.0.0").unwrap());
        validate_package(&dir, &context).expect("upgrade");
    }

    #[test]
    fn rejects_oversized_manifest() {
        let dir = unique_dir().join("huge-manifest");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), idle_glb()).unwrap();
        let mut json = String::from(
            r#"{"format":1,"id":"huge-manifest","displayName":"Huge","version":"0.1.0","model":"character.glb","visit":["walk-on"],"animations":{"idle":"Idle","walk":"Idle","talk":"Idle"},"description":""#,
        );
        json.push_str(&"x".repeat((MAX_MANIFEST_BYTES as usize) + 8));
        json.push_str("\"}");
        fs::write(dir.join(MANIFEST_FILE), json).unwrap();
        let error = validate_package(&dir, &empty_context()).unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_MANIFEST_TOO_LARGE));
    }

    #[test]
    fn package_id_slug_rules() {
        assert!(is_package_id("fox"));
        assert!(is_package_id("sleepy-robot"));
        assert!(is_package_id("a1"));
        assert!(!is_package_id(""));
        assert!(!is_package_id("-fox"));
        assert!(!is_package_id("fox-"));
        assert!(!is_package_id("Sleepy"));
        assert!(!is_package_id("sleepy_robot"));
        assert!(!is_package_id(&"a".repeat(65)));
    }

    #[test]
    fn import_fixture_pebble_is_a_valid_package() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pebble");
        let mut context = ValidationContext::default();
        context.reserved_ids = crate::character::reserved_ids();
        let validated = validate_package(&path, &context).expect("pebble imports");
        assert_eq!(validated.manifest.id, "pebble");
        assert_eq!(validated.manifest.display_name, "Pebble");
        assert!(validated.warnings.is_empty());
    }

    #[test]
    fn import_fixture_ripple_is_a_valid_format_4_package() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ripple");
        let mut context = ValidationContext::default();
        context.reserved_ids = crate::character::reserved_ids();
        let validated = validate_package(&path, &context).expect("ripple imports");
        assert_eq!(validated.manifest.id, "ripple");
        assert_eq!(validated.manifest.format, 4);
        assert_eq!(
            validated.manifest.dialogue.water.as_deref(),
            Some("There's water if you want it.")
        );
        assert_eq!(
            validated.manifest.dialogue.take_break.as_deref(),
            Some("You've been at this a while. Step away.")
        );
        assert!(validated.warnings.is_empty());
    }

    #[test]
    fn format_2_dialogue_is_a_list_and_long_work_stays_on_work_complete() {
        let glb = idle_glb();
        let dir = unique_dir().join("list-bot");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("character.glb"), &glb).unwrap();
        fs::write(
            dir.join(MANIFEST_FILE),
            r#"{
                "format": 2,
                "id": "list-bot",
                "displayName": "List Bot",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "dialogue": {
                    "workComplete": { "lines": ["Done.", "Really done."], "longWork": ["That was long."] },
                    "aside": ["A look.", "Another look."]
                }
            }"#,
        )
        .unwrap();
        let validated = validate_package(&dir, &empty_context()).expect("format 2");
        assert_eq!(validated.manifest.format, 2);
        assert_eq!(
            validated.manifest.dialogue.work_complete.as_deref(),
            Some("Done.")
        );

        let rejected = unique_dir().join("string-bot");
        fs::create_dir_all(&rejected).unwrap();
        fs::write(rejected.join("character.glb"), &glb).unwrap();
        fs::write(
            rejected.join(MANIFEST_FILE),
            r#"{
                "format": 2,
                "id": "string-bot",
                "displayName": "String Bot",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "dialogue": { "aside": "One sentence is format 1." }
            }"#,
        )
        .unwrap();
        assert!(validate_package(&rejected, &empty_context()).is_err());

        let paced = unique_dir().join("paced-bot");
        fs::create_dir_all(&paced).unwrap();
        fs::write(paced.join("character.glb"), &glb).unwrap();
        fs::write(
            paced.join(MANIFEST_FILE),
            r#"{
                "format": 3,
                "id": "paced-bot",
                "displayName": "Paced Bot",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["walk-on"],
                "animations": { "idle": "Idle", "walk": "Idle", "talk": "Idle" },
                "plays": { "talk": 2, "walk": 1, "idle": 1 },
                "dialogue": { "aside": ["Still here.", "Still the stone."] }
            }"#,
        )
        .unwrap();
        let validated = validate_package(&paced, &empty_context()).expect("format 3");
        assert_eq!(validated.manifest.format, 3);
        assert_eq!(
            validated.manifest.plays.as_ref().map(|plays| plays.talk),
            Some(2)
        );
        assert_eq!(
            validated
                .manifest
                .plays
                .as_ref()
                .and_then(|plays| plays.idle),
            Some(1)
        );
        assert_eq!(
            validated.manifest.dialogue.aside.as_deref(),
            Some("Still here.")
        );

        let reminded = unique_dir().join("reminded-bot");
        fs::create_dir_all(&reminded).unwrap();
        fs::write(reminded.join("character.glb"), &glb).unwrap();
        fs::write(
            reminded.join(MANIFEST_FILE),
            r#"{
                "format": 4,
                "id": "reminded-bot",
                "displayName": "Reminded Bot",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "plays": { "talk": 1 },
                "dialogue": {
                    "water": ["There's water if you want it.", "A glass of water, then I'll go."],
                    "takeBreak": { "lines": ["You've been at this a while. Step away."] }
                }
            }"#,
        )
        .unwrap();
        let validated = validate_package(&reminded, &empty_context()).expect("format 4");
        assert_eq!(validated.manifest.format, 4);
        assert_eq!(
            validated.manifest.dialogue.water.as_deref(),
            Some("There's water if you want it.")
        );
        assert_eq!(
            validated.manifest.dialogue.take_break.as_deref(),
            Some("You've been at this a while. Step away.")
        );

        let format_3_water = unique_dir().join("format-3-water");
        fs::create_dir_all(&format_3_water).unwrap();
        fs::write(format_3_water.join("character.glb"), &glb).unwrap();
        fs::write(
            format_3_water.join(MANIFEST_FILE),
            r#"{
                "format": 3,
                "id": "format-3-water",
                "displayName": "Format 3 Water",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "plays": { "talk": 1 },
                "dialogue": { "water": ["There's water if you want it."] }
            }"#,
        )
        .unwrap();
        let error = validate_package(&format_3_water, &empty_context()).unwrap_err();
        assert!(error.iter().any(|diagnostic| {
            diagnostic.field.as_deref() == Some("dialogue.water")
                || diagnostic.message.contains("water")
        }));

        let format_4_string = unique_dir().join("format-4-string");
        fs::create_dir_all(&format_4_string).unwrap();
        fs::write(format_4_string.join("character.glb"), &glb).unwrap();
        fs::write(
            format_4_string.join(MANIFEST_FILE),
            r#"{
                "format": 4,
                "id": "format-4-string",
                "displayName": "Format 4 String",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "plays": { "talk": 1 },
                "dialogue": { "water": "There's water if you want it." }
            }"#,
        )
        .unwrap();
        assert!(validate_package(&format_4_string, &empty_context()).is_err());

        let format_4_no_plays = unique_dir().join("format-4-no-plays");
        fs::create_dir_all(&format_4_no_plays).unwrap();
        fs::write(format_4_no_plays.join("character.glb"), &glb).unwrap();
        fs::write(
            format_4_no_plays.join(MANIFEST_FILE),
            r#"{
                "format": 4,
                "id": "format-4-no-plays",
                "displayName": "Format 4 No Plays",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "dialogue": { "water": ["There's water if you want it."] }
            }"#,
        )
        .unwrap();
        let error = validate_package(&format_4_no_plays, &empty_context()).unwrap_err();
        assert!(error
            .iter()
            .any(|diagnostic| diagnostic.field.as_deref() == Some("plays")));

        let counted = unique_dir().join("counted-format-1");
        fs::create_dir_all(&counted).unwrap();
        fs::write(counted.join("character.glb"), &glb).unwrap();
        fs::write(
            counted.join(MANIFEST_FILE),
            r#"{
                "format": 1,
                "id": "counted-format-1",
                "displayName": "Counted",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "plays": { "talk": 2 }
            }"#,
        )
        .unwrap();
        let error = validate_package(&counted, &empty_context()).unwrap_err();
        assert!(error
            .iter()
            .any(|diagnostic| diagnostic.field.as_deref() == Some("plays")));

        let zero = unique_dir().join("zero-plays");
        fs::create_dir_all(&zero).unwrap();
        fs::write(zero.join("character.glb"), &glb).unwrap();
        fs::write(
            zero.join(MANIFEST_FILE),
            r#"{
                "format": 3,
                "id": "zero-plays",
                "displayName": "Zero",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "plays": { "talk": 1, "idle": 0 }
            }"#,
        )
        .unwrap();
        let error = validate_package(&zero, &empty_context()).unwrap_err();
        assert!(error.iter().any(|diagnostic| {
            diagnostic.field.as_deref() == Some("plays.idle") && diagnostic.message.contains("Zero")
        }));

        let tagged = unique_dir().join("tagged-aside");
        fs::create_dir_all(&tagged).unwrap();
        fs::write(tagged.join("character.glb"), &glb).unwrap();
        fs::write(
            tagged.join(MANIFEST_FILE),
            r#"{
                "format": 2,
                "id": "tagged-aside",
                "displayName": "Tagged Aside",
                "version": "0.1.0",
                "model": "character.glb",
                "visit": ["in-place"],
                "animations": { "idle": "Idle", "talk": "Idle" },
                "dialogue": { "aside": { "lines": ["Hi."], "longWork": ["No."] } }
            }"#,
        )
        .unwrap();
        let error = validate_package(&tagged, &empty_context()).unwrap_err();
        assert!(error
            .iter()
            .any(|diagnostic| diagnostic.message.contains("workComplete")));
    }
}
