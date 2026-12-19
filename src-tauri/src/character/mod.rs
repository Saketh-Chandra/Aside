mod author;
mod glb;
mod identity;
mod install;
mod state;
pub mod validate;

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use semver::Version;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::{
    persist::{self, character_state_path, characters_dir},
    Runtime,
};

pub use state::{load_state, CharacterState, FOX_ID, SCOUT_ID, SPIDER_MAN_ID};
pub use validate::{
    Diagnostic, Dialogue, Manifest, Presentation, ValidationContext, CODE_RELOAD_DOWNGRADE,
    CODE_RELOAD_SAME_VERSION,
};

use install::{
    copy_package, recover_temp_dirs, remove_dir_nofollow, replace_installed, staging_path,
};
use validate::{validate_package, CODE_IO_ERROR};

const SCOUT_DISPLAY_NAME: &str = "Scout";
const SCOUT_VERSION: &str = "0.1.0";
const SCOUT_MODEL: &str = "character.glb";
const FOX_DISPLAY_NAME: &str = "Fox";
const FOX_VERSION: &str = "0.1.0";
const FOX_MODEL: &str = "Fox.glb";
const SPIDER_DISPLAY_NAME: &str = "Spider-Man";
const SPIDER_VERSION: &str = "0.1.0";
const SPIDER_MODEL: &str = "character.glb";
const INVENTORY_EVENT: &str = "characters://inventory";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CharacterSource {
    Builtin,
    Imported,
    Development,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterRecord {
    pub id: String,
    pub display_name: String,
    pub version: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub source: CharacterSource,
    pub enabled: bool,
    pub selected: bool,
    pub available: bool,
    pub installed_path: Option<String>,
    pub model_path: Option<String>,
    pub model: Option<String>,
    pub visit: Option<Vec<validate::VisitVariant>>,
    pub animations: Option<validate::Animations>,
    pub format: Option<u32>,
    pub plays: Option<validate::Plays>,
    pub dialogue: Option<Dialogue>,
    pub presentation: Option<Presentation>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingSnapshot {
    pub kind: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterInventory {
    pub selected_id: String,
    pub pending: Option<PendingSnapshot>,
    pub characters: Vec<CharacterRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MutationStatus {
    Applied,
    Waiting,
    NeedsConfirmation,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationResult {
    pub status: MutationStatus,
    pub inventory: CharacterInventory,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedCharacter {
    pub id: String,
    pub display_name: String,
    pub version: String,
    pub model: String,
    pub model_path: Option<String>,
    pub bundled: bool,
    pub visit: Vec<validate::VisitVariant>,
    pub animations: validate::Animations,
    pub format: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plays: Option<validate::Plays>,
    pub dialogue: Dialogue,
    pub presentation: Presentation,
}

pub enum PendingPackageOp {
    Reload { id: String, staging: PathBuf },
    Remove { id: String },
}

pub fn reserved_ids() -> HashSet<String> {
    HashSet::from([
        SCOUT_ID.to_string(),
        FOX_ID.to_string(),
        SPIDER_MAN_ID.to_string(),
    ])
}

pub fn prepare_characters_dir(data_dir: &Path) -> PathBuf {
    let root = characters_dir(data_dir);
    let _ = fs::create_dir_all(&root);
    recover_temp_dirs(&root);
    root
}

pub fn scan_inventory(
    data_dir: &Path,
    state: &CharacterState,
    pending: Option<&PendingPackageOp>,
    debug: bool,
) -> CharacterInventory {
    let root = characters_dir(data_dir);
    let mut characters = vec![scout_record(state)];
    if debug {
        characters.push(fox_record(state));
        characters.push(spider_record(state));
    }

    if let Ok(entries) = fs::read_dir(&root) {
        let mut imported = Vec::new();
        for entry in entries.flatten() {
            let name = match entry.file_name().into_string() {
                Ok(name) => name,
                Err(_) => continue,
            };
            if name.starts_with('.') || reserved_ids().contains(&name) {
                continue;
            }
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if validate::is_link(&meta) || !meta.is_dir() {
                continue;
            }
            imported.push(scan_imported(&path, &name, state));
        }
        imported.sort_by(|a, b| {
            a.display_name
                .to_lowercase()
                .cmp(&b.display_name.to_lowercase())
        });
        characters.extend(imported);
    }

    let mut selected_id = state.selected_id.clone();
    let selected_ok = characters
        .iter()
        .any(|character| character.id == selected_id && character.available && character.enabled);
    if !selected_ok {
        selected_id = SCOUT_ID.to_string();
    }

    for character in &mut characters {
        character.selected = character.id == selected_id;
        if character.id == SCOUT_ID {
            character.enabled = true;
        }
    }

    CharacterInventory {
        selected_id,
        pending: pending.map(|op| match op {
            PendingPackageOp::Reload { id, .. } => PendingSnapshot {
                kind: "reload".into(),
                id: id.clone(),
            },
            PendingPackageOp::Remove { id } => PendingSnapshot {
                kind: "remove".into(),
                id: id.clone(),
            },
        }),
        characters,
    }
}

pub fn persist_state(data_dir: &Path, state: &CharacterState) {
    if let Err(error) = persist::write_json(&character_state_path(data_dir), state) {
        eprintln!("failed to persist character state: {error}");
    }
}

pub fn emit_inventory(app: &AppHandle, inventory: &CharacterInventory) {
    if let Err(error) = app.emit(INVENTORY_EVENT, inventory) {
        eprintln!("failed to emit character inventory: {error}");
    }
}

pub fn current_inventory(app: &AppHandle) -> CharacterInventory {
    let runtime = app.state::<Runtime>();
    let state = crate::lock(&runtime.character_state).clone();
    let pending = crate::lock(&runtime.pending_package_op);
    scan_inventory(
        &runtime.data_dir,
        &state,
        pending.as_ref(),
        cfg!(debug_assertions),
    )
}

pub fn sync_selected_character(app: &AppHandle) -> CharacterInventory {
    let inventory = current_inventory(app);
    let runtime = app.state::<Runtime>();
    {
        let mut state = crate::lock(&runtime.character_state);
        if state.selected_id != inventory.selected_id {
            state.selected_id = inventory.selected_id.clone();
            persist_state(&runtime.data_dir, &state);
        }
        let known: HashSet<&str> = inventory
            .characters
            .iter()
            .filter(|character| character.source == CharacterSource::Imported)
            .map(|character| character.id.as_str())
            .collect();
        let before = state.disabled_ids.clone();
        state.disabled_ids.retain(|id| known.contains(id.as_str()));
        if before != state.disabled_ids {
            persist_state(&runtime.data_dir, &state);
        }
    }
    *crate::lock(&runtime.character_id) = inventory.selected_id.clone();
    crate::tray::sync_character_checks(app, &inventory.selected_id);
    inventory
}

pub fn apply_pending_package_ops(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    if !crate::lock(&runtime.appearance).is_idle() {
        return;
    }

    let pending = crate::lock(&runtime.pending_package_op).take();
    let Some(pending) = pending else {
        return;
    };

    match pending {
        PendingPackageOp::Reload { id, staging } => {
            let dest = characters_dir(&runtime.data_dir).join(&id);
            if let Err(error) = replace_installed(&staging, &dest) {
                eprintln!("pending Reload failed: {}", error.message);
            }
        }
        PendingPackageOp::Remove { id } => {
            if let Err(error) = remove_imported(&runtime.data_dir, &id) {
                eprintln!("pending Remove failed: {}", error.message);
            } else {
                crate::lock(&runtime.character_state).forget(&id);
                persist_state(&runtime.data_dir, &crate::lock(&runtime.character_state));
            }
        }
    }

    drop(runtime);
    let inventory = sync_selected_character(app);
    emit_inventory(app, &inventory);
}

#[tauri::command]
pub fn get_character_inventory(app: AppHandle) -> CharacterInventory {
    sync_selected_character(&app)
}

#[tauri::command]
pub fn import_character(source_path: String, app: AppHandle) -> MutationResult {
    mutate(&app, |ctx| import_from(ctx, Path::new(&source_path)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorCharacterInput {
    pub source_glb: String,
    pub display_name: String,
    pub visit: String,
    pub idle: String,
    pub talk: String,
    pub entrance: Option<String>,
    #[serde(default = "default_play_count")]
    pub talk_plays: u32,
    #[serde(default = "default_play_count")]
    pub entrance_plays: u32,
    #[serde(default)]
    pub idle_plays: Option<u32>,
    pub confirm_replace: bool,
}

fn default_play_count() -> u32 {
    1
}

#[tauri::command]
pub fn list_glb_clips(path: String) -> Result<Vec<String>, String> {
    read_glb_clips(Path::new(&path)).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect::<Vec<_>>()
            .join(" ")
    })
}

pub(crate) fn read_glb_clips(path: &Path) -> Result<Vec<String>, Vec<Diagnostic>> {
    let bytes = fs::read(path).map_err(|error| vec![Diagnostic::io(path, &error)])?;
    glb::list_clips(&bytes)
}

#[tauri::command]
pub fn author_character(input: AuthorCharacterInput, app: AppHandle) -> MutationResult {
    mutate(&app, |ctx| author_from(ctx, input))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestAppearanceInput {
    pub source_glb: String,
    pub display_name: String,
    pub visit: String,
    pub idle: String,
    pub talk: String,
    pub entrance: Option<String>,
    #[serde(default = "default_play_count")]
    pub talk_plays: u32,
    #[serde(default = "default_play_count")]
    pub entrance_plays: u32,
    #[serde(default)]
    pub idle_plays: Option<u32>,
}

#[tauri::command]
pub fn test_authored_appearance(input: TestAppearanceInput, app: AppHandle) -> Result<(), String> {
    let preview = appearance_preview(&input)?;
    app.asset_protocol_scope()
        .allow_file(&preview.model_path)
        .map_err(|error| error.to_string())?;
    crate::queue_preview_appearance(&app, preview)
}

fn appearance_preview(
    input: &TestAppearanceInput,
) -> Result<crate::appearance::AppearancePreview, String> {
    if input.visit != "walk-on" && input.visit != "in-place" {
        return Err("Choose walk-on or in-place.".into());
    }
    let source = Path::new(&input.source_glb);
    let bytes = fs::read(source).map_err(|_| "That model could not be read.".to_string())?;
    let clips = glb::list_clips(&bytes).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect::<Vec<_>>()
            .join(" ")
    })?;
    require_clip(&clips, &input.idle, "idle")?;
    require_clip(&clips, &input.talk, "talk")?;
    let walk = if input.visit == "walk-on" {
        let entrance = input.entrance.as_deref().unwrap_or("").trim();
        if entrance.is_empty() {
            return Err("Choose an entrance Clip.".into());
        }
        require_clip(&clips, entrance, "entrance")?;
        Some(entrance.to_string())
    } else {
        None
    };
    let display_name = input.display_name.trim();
    require_play_count(input.talk_plays)?;
    if input.visit == "walk-on" {
        require_play_count(input.entrance_plays)?;
    }
    if let Some(idle) = input.idle_plays {
        require_play_count(idle)?;
    }
    Ok(crate::appearance::AppearancePreview {
        display_name: if display_name.is_empty() {
            "Preview".to_string()
        } else {
            display_name.to_string()
        },
        model_path: source.display().to_string(),
        visit: vec![input.visit.clone()],
        idle: input.idle.clone(),
        talk: input.talk.clone(),
        walk,
        talk_plays: input.talk_plays,
        entrance_plays: input.entrance_plays,
        idle_plays: input.idle_plays,
    })
}

fn require_play_count(count: u32) -> Result<(), String> {
    if count >= 1 {
        Ok(())
    } else {
        Err("A Play count is a whole number of at least 1. Zero is not a count.".into())
    }
}

fn require_clip(clips: &[String], name: &str, role: &str) -> Result<(), String> {
    if clips.iter().any(|clip| clip == name) {
        Ok(())
    } else {
        Err(format!("The {role} Clip \"{name}\" is not in the model."))
    }
}

fn author_from(ctx: &MutationCtx<'_>, input: AuthorCharacterInput) -> MutationResult {
    let package_id = match identity::package_id_from_display_name(&input.display_name) {
        Ok(id) => id,
        Err(diagnostic) => return failed(ctx.app, vec![diagnostic]),
    };
    if let Some(diagnostic) = identity::reserved_package_id(&package_id) {
        return failed(ctx.app, vec![diagnostic]);
    }

    let source = Path::new(&input.source_glb);
    let glb = match fs::read(source) {
        Ok(bytes) => bytes,
        Err(error) => {
            return failed(ctx.app, vec![Diagnostic::io(source, &error)]);
        }
    };
    if glb.len() as u64 > validate::MAX_PACKAGE_BYTES {
        return failed(
            ctx.app,
            vec![Diagnostic::new(
                validate::CODE_PACKAGE_TOO_LARGE,
                "That model is too large to add.",
            )],
        );
    }

    let existing = ctx
        .inventory
        .characters
        .iter()
        .find(|character| character.id == package_id);
    if let Some(record) = existing {
        if record.source != CharacterSource::Imported {
            return failed(
                ctx.app,
                vec![Diagnostic::new(
                    validate::CODE_RESERVED_ID,
                    format!("\"{package_id}\" is reserved and cannot be added."),
                )],
            );
        }
        if !input.confirm_replace {
            return MutationResult {
                status: MutationStatus::NeedsConfirmation,
                inventory: current_inventory(ctx.app),
                diagnostics: vec![Diagnostic::new(
                    validate::CODE_DUPLICATE_ID,
                    format!(
                        "Replace Aside's copy of {}? The file you picked stays where it is, and Dialogue stays as it is.",
                        record.display_name
                    ),
                )],
            };
        }
    }

    let replacing = existing.is_some();
    let installed_manifest = existing.and_then(read_installed_manifest);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("aside-author-{package_id}-{nanos}"));
    let entrance = input.entrance.as_deref();
    let written = author::write_authored_package(
        &dir,
        &author::AuthorRequest {
            display_name: input.display_name.trim(),
            package_id: &package_id,
            visit: &input.visit,
            idle: &input.idle,
            talk: &input.talk,
            entrance,
            talk_plays: input.talk_plays,
            entrance_plays: input.entrance_plays,
            idle_plays: input.idle_plays,
            glb: &glb,
            installed_manifest: installed_manifest.as_ref(),
        },
    );
    let result = match written {
        Err(diagnostics) => failed(ctx.app, diagnostics),
        Ok(()) if replacing => reload_from(ctx, &package_id, &dir, true),
        Ok(()) => import_from(ctx, &dir),
    };
    let _ = remove_dir_nofollow(&dir);
    result
}

fn read_installed_manifest(record: &CharacterRecord) -> Option<serde_json::Value> {
    let path = Path::new(record.installed_path.as_ref()?).join(validate::MANIFEST_FILE);
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[tauri::command]
pub fn reload_character(
    id: String,
    source_path: String,
    confirm_version: bool,
    app: AppHandle,
) -> MutationResult {
    mutate(&app, |ctx| {
        reload_from(ctx, &id, Path::new(&source_path), confirm_version)
    })
}

#[tauri::command]
pub fn remove_character(id: String, app: AppHandle) -> MutationResult {
    mutate(&app, |ctx| remove_now(ctx, &id))
}

#[tauri::command]
pub fn set_character_enabled(
    id: String,
    enabled: bool,
    app: AppHandle,
) -> Result<CharacterInventory, String> {
    let runtime = app.state::<Runtime>();
    let inventory = current_inventory(&app);
    let Some(record) = inventory
        .characters
        .iter()
        .find(|character| character.id == id)
    else {
        return Err("That Character is not installed.".into());
    };
    if record.source != CharacterSource::Imported {
        return Err("Only imported Characters can be disabled.".into());
    }

    crate::lock(&runtime.character_state).set_disabled(&id, !enabled);
    persist_state(&runtime.data_dir, &crate::lock(&runtime.character_state));
    drop(runtime);
    let inventory = sync_selected_character(&app);
    emit_inventory(&app, &inventory);
    Ok(inventory)
}

#[tauri::command]
pub fn select_character(id: String, app: AppHandle) -> Result<CharacterInventory, String> {
    select_character_id(&app, &id)
}

pub fn select_character_id(app: &AppHandle, id: &str) -> Result<CharacterInventory, String> {
    let inventory = current_inventory(app);
    let Some(record) = inventory
        .characters
        .iter()
        .find(|character| character.id == id)
    else {
        return Err("That Character is not installed.".into());
    };
    if !record.available {
        return Err("That Character is unavailable until it is Reloaded.".into());
    }
    if !record.enabled {
        return Err("Enable that Character before selecting it.".into());
    }

    let runtime = app.state::<Runtime>();
    crate::lock(&runtime.character_state).select(id);
    persist_state(&runtime.data_dir, &crate::lock(&runtime.character_state));
    drop(runtime);
    let inventory = sync_selected_character(app);
    emit_inventory(app, &inventory);
    Ok(inventory)
}

#[tauri::command]
pub fn reveal_character(id: String, app: AppHandle) -> Result<(), String> {
    let inventory = current_inventory(&app);
    let record = inventory
        .characters
        .iter()
        .find(|character| character.id == id)
        .ok_or_else(|| "That Character is not installed.".to_string())?;
    let path = record
        .installed_path
        .as_ref()
        .ok_or_else(|| "Aside does not keep a managed folder for that Character.".to_string())?;
    reveal_in_file_manager(Path::new(path))
}

#[tauri::command]
pub fn open_package_format_docs(app: AppHandle) -> Result<(), String> {
    let path = package_format_doc_path(&app);
    if !path.exists() {
        return Err("The Character Package format document is missing.".into());
    }
    app.opener()
        .open_path(path.to_string_lossy().as_ref(), None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn resolve_character(id: String, app: AppHandle) -> Result<ResolvedCharacter, String> {
    let inventory = current_inventory(&app);
    let record = inventory
        .characters
        .iter()
        .find(|character| character.id == id)
        .ok_or_else(|| format!("Unknown character \"{id}\"."))?;
    if !record.available {
        return Err(format!("Character \"{id}\" is unavailable."));
    }
    resolved_from(record)
}

struct MutationCtx<'a> {
    app: &'a AppHandle,
    data_dir: PathBuf,
    inventory: CharacterInventory,
}

fn mutate(app: &AppHandle, op: impl FnOnce(&MutationCtx<'_>) -> MutationResult) -> MutationResult {
    let runtime = app.state::<Runtime>();
    let _gate = crate::lock(&runtime.package_lock);
    let ctx = MutationCtx {
        app,
        data_dir: runtime.data_dir.clone(),
        inventory: current_inventory(app),
    };
    let result = op(&ctx);
    if matches!(
        result.status,
        MutationStatus::Applied | MutationStatus::Waiting
    ) {
        emit_inventory(app, &result.inventory);
    }
    result
}

fn import_from(ctx: &MutationCtx<'_>, source: &Path) -> MutationResult {
    let context = import_context(&ctx.inventory);
    match validate_package(source, &context) {
        Err(diagnostics) => failed(ctx.app, diagnostics),
        Ok(validated) => {
            let id = validated.manifest.id.clone();
            match stage_and_install(ctx, source, &id, false) {
                Ok(()) => {
                    let runtime = ctx.app.state::<Runtime>();
                    crate::lock(&runtime.character_state).select(&id);
                    persist_state(&runtime.data_dir, &crate::lock(&runtime.character_state));
                    drop(runtime);
                    applied(ctx.app)
                }
                Err(diagnostics) => failed(ctx.app, diagnostics),
            }
        }
    }
}

fn reload_from(
    ctx: &MutationCtx<'_>,
    id: &str,
    source: &Path,
    confirm_version: bool,
) -> MutationResult {
    let Some(record) = ctx
        .inventory
        .characters
        .iter()
        .find(|character| character.id == id)
    else {
        return failed(
            ctx.app,
            vec![Diagnostic::new(
                CODE_IO_ERROR,
                "That Character is not installed.",
            )],
        );
    };
    if record.source != CharacterSource::Imported {
        return failed(
            ctx.app,
            vec![Diagnostic::new(
                CODE_IO_ERROR,
                "Only imported Characters can be Reloaded.",
            )],
        );
    }

    let mut context = import_context(&ctx.inventory);
    context.occupied_ids.remove(id);
    context.occupied_labels.remove(id);
    context.expected_id = Some(id.to_string());
    context.installed_version = record
        .version
        .as_deref()
        .and_then(|version| Version::parse(version).ok());
    context.confirm_version = confirm_version;

    match validate_package(source, &context) {
        Err(diagnostics) if is_version_confirmation(&diagnostics) => MutationResult {
            status: MutationStatus::NeedsConfirmation,
            inventory: current_inventory(ctx.app),
            diagnostics,
        },
        Err(diagnostics) => failed(ctx.app, diagnostics),
        Ok(_) => {
            let root = characters_dir(&ctx.data_dir);
            let staging = staging_path(&root, id);
            let _ = remove_dir_nofollow(&staging);
            if let Err(diagnostics) = copy_package(source, &staging) {
                return failed(ctx.app, diagnostics);
            }
            if let Err(diagnostics) = validate_package(&staging, &context) {
                let _ = remove_dir_nofollow(&staging);
                return failed(ctx.app, diagnostics);
            }

            if character_is_busy(ctx.app, id) {
                replace_pending(
                    ctx.app,
                    PendingPackageOp::Reload {
                        id: id.to_string(),
                        staging,
                    },
                );
                return waiting(ctx.app);
            }

            let dest = root.join(id);
            if let Err(error) = replace_installed(&staging, &dest) {
                return failed(ctx.app, vec![error]);
            }
            applied(ctx.app)
        }
    }
}

fn remove_now(ctx: &MutationCtx<'_>, id: &str) -> MutationResult {
    let Some(record) = ctx
        .inventory
        .characters
        .iter()
        .find(|character| character.id == id)
    else {
        return failed(
            ctx.app,
            vec![Diagnostic::new(
                CODE_IO_ERROR,
                "That Character is not installed.",
            )],
        );
    };
    if record.source != CharacterSource::Imported {
        return failed(
            ctx.app,
            vec![Diagnostic::new(
                CODE_IO_ERROR,
                "Only imported Characters can be Removed.",
            )],
        );
    }

    if character_is_busy(ctx.app, id) {
        replace_pending(ctx.app, PendingPackageOp::Remove { id: id.to_string() });
        return waiting(ctx.app);
    }

    if let Err(error) = remove_imported(&ctx.data_dir, id) {
        return failed(ctx.app, vec![error]);
    }
    let runtime = ctx.app.state::<Runtime>();
    crate::lock(&runtime.character_state).forget(id);
    persist_state(&runtime.data_dir, &crate::lock(&runtime.character_state));
    drop(runtime);
    applied(ctx.app)
}

fn stage_and_install(
    ctx: &MutationCtx<'_>,
    source: &Path,
    id: &str,
    replace: bool,
) -> Result<(), Vec<Diagnostic>> {
    let root = characters_dir(&ctx.data_dir);
    let dest = root.join(id);
    if dest.exists() && !replace {
        return Err(vec![Diagnostic::new(
            validate::CODE_DUPLICATE_ID,
            format!("A Character with ID \"{id}\" is already installed."),
        )
        .with_field("id")]);
    }

    let staging = staging_path(&root, id);
    let _ = remove_dir_nofollow(&staging);
    copy_package(source, &staging)?;
    let context = import_context(&ctx.inventory);
    if let Err(diagnostics) = validate_package(&staging, &context) {
        let _ = remove_dir_nofollow(&staging);
        return Err(diagnostics);
    }
    replace_installed(&staging, &dest).map_err(|error| vec![error])
}

fn remove_imported(data_dir: &Path, id: &str) -> Result<(), Diagnostic> {
    remove_dir_nofollow(&characters_dir(data_dir).join(id))
}

fn replace_pending(app: &AppHandle, next: PendingPackageOp) {
    let runtime = app.state::<Runtime>();
    let previous = crate::lock(&runtime.pending_package_op).replace(next);
    if let Some(PendingPackageOp::Reload { staging, .. }) = previous {
        let _ = remove_dir_nofollow(&staging);
    }
}

fn character_is_busy(app: &AppHandle, id: &str) -> bool {
    let runtime = app.state::<Runtime>();
    let appearance = crate::lock(&runtime.appearance);
    !appearance.is_idle() && appearance.active_character_id() == Some(id)
}

pub(crate) fn validation_context(inventory: &CharacterInventory) -> ValidationContext {
    import_context(inventory)
}

fn import_context(inventory: &CharacterInventory) -> ValidationContext {
    let mut occupied_ids = reserved_ids();
    let mut occupied_labels = HashMap::new();
    occupied_labels.insert(SCOUT_ID.to_string(), "Scout (built-in)".into());
    occupied_labels.insert(FOX_ID.to_string(), "Fox (development)".into());
    occupied_labels.insert(SPIDER_MAN_ID.to_string(), "Spider-Man (development)".into());
    for character in &inventory.characters {
        occupied_ids.insert(character.id.clone());
        let availability = if character.available {
            if character.enabled {
                ""
            } else {
                "disabled"
            }
        } else {
            "unavailable"
        };
        let source = match character.source {
            CharacterSource::Builtin => "built-in",
            CharacterSource::Imported => "imported",
            CharacterSource::Development => "development",
        };
        let label = if availability.is_empty() {
            format!("{} ({source})", character.display_name)
        } else {
            format!("{} ({availability})", character.display_name)
        };
        occupied_labels.insert(character.id.clone(), label);
    }
    ValidationContext {
        reserved_ids: reserved_ids(),
        occupied_ids,
        occupied_labels,
        expected_id: None,
        installed_version: None,
        confirm_version: false,
    }
}

fn is_version_confirmation(diagnostics: &[Diagnostic]) -> bool {
    !diagnostics.is_empty()
        && diagnostics.iter().all(|diagnostic| {
            diagnostic.code == CODE_RELOAD_SAME_VERSION || diagnostic.code == CODE_RELOAD_DOWNGRADE
        })
}

fn applied(app: &AppHandle) -> MutationResult {
    MutationResult {
        status: MutationStatus::Applied,
        inventory: sync_selected_character(app),
        diagnostics: Vec::new(),
    }
}

fn waiting(app: &AppHandle) -> MutationResult {
    MutationResult {
        status: MutationStatus::Waiting,
        inventory: sync_selected_character(app),
        diagnostics: Vec::new(),
    }
}

fn failed(app: &AppHandle, diagnostics: Vec<Diagnostic>) -> MutationResult {
    let summary = if diagnostics.is_empty() {
        "Character change failed.".to_string()
    } else {
        diagnostics
            .iter()
            .map(|diagnostic| format!("[{}] {}", diagnostic.code, diagnostic.message))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let runtime = app.state::<crate::Runtime>();
    crate::diag::append(&runtime.data_dir, &summary);
    drop(runtime);
    MutationResult {
        status: MutationStatus::Failed,
        inventory: current_inventory(app),
        diagnostics,
    }
}

fn scout_record(state: &CharacterState) -> CharacterRecord {
    CharacterRecord {
        id: SCOUT_ID.into(),
        display_name: SCOUT_DISPLAY_NAME.into(),
        version: Some(SCOUT_VERSION.into()),
        author: Some("Aside".into()),
        description: Some(
            "An original checker robot who looks in, names the break, and leaves.".into(),
        ),
        source: CharacterSource::Builtin,
        enabled: true,
        selected: state.selected_id == SCOUT_ID,
        available: true,
        installed_path: None,
        model_path: None,
        model: Some(SCOUT_MODEL.into()),
        visit: Some(vec![validate::VisitVariant::WalkOn]),
        animations: Some(validate::Animations {
            idle: "idle".into(),
            walk: Some("walk".into()),
            talk: "talk".into(),
        }),
        format: Some(2),
        dialogue: Some(Dialogue {
            test_appearance: Some("Checking the edge. That's the visit.".into()),
            work_complete: Some("Work interval's done. Take the break.".into()),
            break_complete: Some("Break's over. Back to it.".into()),
            aside: Some("A short look-in. The break still counts.".into()),
            water: None,
            take_break: None,
        }),
        presentation: Some(Presentation::default()),
        plays: None,
        diagnostics: Vec::new(),
    }
}

fn fox_record(state: &CharacterState) -> CharacterRecord {
    CharacterRecord {
        id: FOX_ID.into(),
        display_name: FOX_DISPLAY_NAME.into(),
        version: Some(FOX_VERSION.into()),
        author: None,
        description: None,
        source: CharacterSource::Development,
        enabled: true,
        selected: state.selected_id == FOX_ID,
        available: true,
        installed_path: None,
        model_path: None,
        model: Some(FOX_MODEL.into()),
        visit: Some(vec![validate::VisitVariant::WalkOn]),
        animations: Some(validate::Animations {
            idle: "Survey".into(),
            walk: Some("Walk".into()),
            talk: "Survey".into(),
        }),
        format: Some(1),
        dialogue: Some(Dialogue {
            test_appearance: Some("Just checking in.".into()),
            work_complete: None,
            break_complete: None,
            aside: None,
            water: None,
            take_break: None,
        }),
        presentation: Some(Presentation::default()),
        plays: None,
        diagnostics: Vec::new(),
    }
}

fn spider_record(state: &CharacterState) -> CharacterRecord {
    CharacterRecord {
        id: SPIDER_MAN_ID.into(),
        display_name: SPIDER_DISPLAY_NAME.into(),
        version: Some(SPIDER_VERSION.into()),
        author: None,
        description: None,
        source: CharacterSource::Development,
        enabled: true,
        selected: state.selected_id == SPIDER_MAN_ID,
        available: true,
        installed_path: None,
        model_path: None,
        model: Some(SPIDER_MODEL.into()),
        visit: Some(vec![validate::VisitVariant::WalkOn]),
        animations: Some(validate::Animations {
            idle: "Armature|hero_spiderman01_S12@idle".into(),
            walk: Some("Armature|hero_spiderman01_S12@walk".into()),
            talk: "Armature|hero_spiderman01_S12@dialog_speak".into(),
        }),
        format: Some(1),
        dialogue: Some(Dialogue {
            test_appearance: Some("Checking the edge.".into()),
            work_complete: None,
            break_complete: None,
            aside: None,
            water: None,
            take_break: None,
        }),
        presentation: Some(Presentation {
            rotate_z_deg: Some(180.0),
        }),
        plays: None,
        diagnostics: Vec::new(),
    }
}

fn scan_imported(path: &Path, folder_id: &str, state: &CharacterState) -> CharacterRecord {
    let mut context = ValidationContext::default();
    context.expected_id = Some(folder_id.to_string());
    context.confirm_version = true;
    match validate_package(path, &context) {
        Ok(validated) => CharacterRecord {
            id: validated.manifest.id.clone(),
            display_name: validated.manifest.display_name.clone(),
            version: Some(validated.manifest.version.clone()),
            author: validated.manifest.author.clone(),
            description: validated.manifest.description.clone(),
            source: CharacterSource::Imported,
            enabled: !state.is_disabled(&validated.manifest.id),
            selected: false,
            available: true,
            installed_path: Some(path.display().to_string()),
            model_path: Some(path.join(&validated.manifest.model).display().to_string()),
            model: Some(validated.manifest.model.clone()),
            visit: Some(validated.manifest.visit.clone()),
            animations: Some(validated.manifest.animations.clone()),
            format: Some(validated.manifest.format),
            dialogue: Some(validated.manifest.dialogue.clone()),
            presentation: Some(validated.manifest.presentation.clone()),
            plays: validated.manifest.plays.clone(),
            diagnostics: Vec::new(),
        },
        Err(diagnostics) => {
            let peeked = peek_manifest(path);
            CharacterRecord {
                id: folder_id.to_string(),
                display_name: peeked
                    .as_ref()
                    .map(|manifest| manifest.display_name.clone())
                    .unwrap_or_else(|| folder_id.to_string()),
                version: peeked.as_ref().map(|manifest| manifest.version.clone()),
                author: peeked.as_ref().and_then(|manifest| manifest.author.clone()),
                description: peeked
                    .as_ref()
                    .and_then(|manifest| manifest.description.clone()),
                source: CharacterSource::Imported,
                enabled: !state.is_disabled(folder_id),
                selected: false,
                available: false,
                installed_path: Some(path.display().to_string()),
                model_path: None,
                model: None,
                visit: None,
                animations: None,
                format: peeked.as_ref().map(|manifest| manifest.format),
                dialogue: None,
                presentation: None,
                plays: None,
                diagnostics,
            }
        }
    }
}

fn peek_manifest(path: &Path) -> Option<Manifest> {
    let bytes = fs::read(path.join(validate::MANIFEST_FILE)).ok()?;
    validate_package(path, &ValidationContext::default())
        .ok()
        .map(|validated| validated.manifest)
        .or_else(|| serde_json::from_slice(&bytes).ok())
}

fn resolved_from(record: &CharacterRecord) -> Result<ResolvedCharacter, String> {
    let bundled = matches!(
        record.source,
        CharacterSource::Builtin | CharacterSource::Development
    );
    Ok(ResolvedCharacter {
        id: record.id.clone(),
        display_name: record.display_name.clone(),
        version: record.version.clone().unwrap_or_else(|| "0.0.0".into()),
        model: record
            .model
            .clone()
            .ok_or_else(|| "Character model is missing.".to_string())?,
        model_path: record.model_path.clone(),
        bundled,
        visit: record
            .visit
            .clone()
            .ok_or_else(|| "Character visit variants are missing.".to_string())?,
        animations: record
            .animations
            .clone()
            .ok_or_else(|| "Character animations are missing.".to_string())?,
        format: record.format.unwrap_or(1),
        plays: record.plays.clone(),
        dialogue: record.dialogue.clone().unwrap_or_default(),
        presentation: record.presentation.clone().unwrap_or_default(),
    })
}

fn package_format_doc_path(app: &AppHandle) -> PathBuf {
    if let Ok(path) = app.path().resolve(
        "CHARACTER_PACKAGE_FORMAT_1.md",
        tauri::path::BaseDirectory::Resource,
    ) {
        if path.exists() {
            return path;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Docs/CHARACTER_PACKAGE_FORMAT_1.md")
}

pub(crate) fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", &path.to_string_lossy()])
            .spawn()
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let folder = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        Command::new("xdg-open")
            .arg(folder)
            .spawn()
            .map_err(|error| error.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scout_is_always_enabled_in_inventory() {
        let mut state = CharacterState::default();
        state.set_disabled(SCOUT_ID, true);
        let dir = std::env::temp_dir().join(format!(
            "aside-inv-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let inventory = scan_inventory(&dir, &state, None, false);
        let scout = inventory
            .characters
            .iter()
            .find(|character| character.id == SCOUT_ID)
            .unwrap();
        assert!(scout.enabled);
        assert!(scout.available);
        assert_eq!(scout.source, CharacterSource::Builtin);
        assert!(!inventory
            .characters
            .iter()
            .any(|character| character.id == FOX_ID || character.id == SPIDER_MAN_ID));
    }

    #[test]
    fn fox_is_development_only() {
        let state = CharacterState::default();
        let dir = std::env::temp_dir().join(format!(
            "aside-inv-debug-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let inventory = scan_inventory(&dir, &state, None, true);
        let fox = inventory
            .characters
            .iter()
            .find(|character| character.id == FOX_ID)
            .unwrap();
        assert_eq!(fox.source, CharacterSource::Development);
        assert!(fox.enabled);
    }

    #[test]
    fn a_test_appearance_uses_the_form_clips_and_does_not_need_a_package_id() {
        let bytes = glb::encode_glb(
            r#"{"asset":{"version":"2.0"},"animations":[{"name":"Rest","channels":[],"samplers":[]},{"name":"Chat","channels":[],"samplers":[]},{"name":"Swing","channels":[],"samplers":[]}]}"#,
            &[],
        );
        let path = std::env::temp_dir().join(format!(
            "aside-preview-{}.glb",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&path, bytes).unwrap();
        let preview = appearance_preview(&TestAppearanceInput {
            source_glb: path.display().to_string(),
            display_name: "  ".into(),
            visit: "walk-on".into(),
            idle: "Rest".into(),
            talk: "Chat".into(),
            entrance: Some("Swing".into()),
            talk_plays: 2,
            entrance_plays: 1,
            idle_plays: Some(1),
        })
        .unwrap();
        assert_eq!(preview.display_name, "Preview");
        assert_eq!(preview.visit, vec!["walk-on".to_string()]);
        assert_eq!(preview.walk.as_deref(), Some("Swing"));
        assert_eq!(preview.talk_plays, 2);
        assert_eq!(preview.idle_plays, Some(1));
        let missing = appearance_preview(&TestAppearanceInput {
            source_glb: path.display().to_string(),
            display_name: "Pebble".into(),
            visit: "in-place".into(),
            idle: "Rest".into(),
            talk: "Missing".into(),
            entrance: None,
            talk_plays: 1,
            entrance_plays: 1,
            idle_plays: None,
        })
        .unwrap_err();
        assert!(missing.contains("talk"));
        assert!(missing.contains("Missing"));
        let _ = fs::remove_file(path);
    }
}
