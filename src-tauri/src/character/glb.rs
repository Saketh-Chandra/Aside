use serde_json::Value;

use super::validate::{Diagnostic, CODE_AMBIGUOUS_CLIP, CODE_EXTERNAL_ASSET, CODE_INVALID_GLB};

const GLB_MAGIC: &[u8; 4] = b"glTF";
const CHUNK_JSON: &[u8; 4] = b"JSON";
const GLB_VERSION: u32 = 2;

pub fn list_clips(bytes: &[u8]) -> Result<Vec<String>, Vec<Diagnostic>> {
    let json = parse_glb_json(bytes).map_err(|diagnostic| vec![diagnostic])?;
    let mut diagnostics = Vec::new();
    reject_external_uris(&json, "buffers", &mut diagnostics);
    reject_external_uris(&json, "images", &mut diagnostics);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let clip_names = animation_names(&json, &mut diagnostics);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    Ok(clip_names)
}

pub fn inspect_glb(bytes: &[u8], idle_clip: &str) -> Result<Vec<String>, Vec<Diagnostic>> {
    let clip_names = list_clips(bytes)?;

    if !clip_names.iter().any(|name| name == idle_clip) {
        return Err(vec![Diagnostic::new(
            super::validate::CODE_IDLE_CLIP_MISSING,
            format!("The idle Clip \"{idle_clip}\" is not in the model."),
        )
        .with_field("animations.idle")
        .with_remedy("Map idle to an animation name that exists in the GLB.")]);
    }

    Ok(clip_names)
}

fn parse_glb_json(bytes: &[u8]) -> Result<Value, Diagnostic> {
    if bytes.len() < 20 {
        return Err(invalid_glb("The GLB header is truncated."));
    }
    if &bytes[0..4] != GLB_MAGIC {
        return Err(invalid_glb("The model is not a GLB container."));
    }

    let version = read_u32(bytes, 4)?;
    if version != GLB_VERSION {
        return Err(invalid_glb(format!(
            "GLB version {version} is not supported."
        )));
    }

    let declared_length = read_u32(bytes, 8)? as usize;
    if declared_length != bytes.len() {
        return Err(invalid_glb("The GLB length does not match the file size."));
    }

    let chunk_len = read_u32(bytes, 12)? as usize;
    let chunk_ty = bytes
        .get(16..20)
        .ok_or_else(|| invalid_glb("The GLB JSON chunk is truncated."))?;
    if chunk_ty != CHUNK_JSON {
        return Err(invalid_glb("The first GLB chunk must be JSON."));
    }

    let json_start: usize = 20;
    let json_end = json_start
        .checked_add(chunk_len)
        .ok_or_else(|| invalid_glb("The GLB JSON chunk is truncated."))?;
    if json_end > bytes.len() {
        return Err(invalid_glb("The GLB JSON chunk is truncated."));
    }

    let json_bytes = &bytes[json_start..json_end];
    serde_json::from_slice(json_bytes)
        .map_err(|error| invalid_glb(format!("The GLB JSON chunk is not valid JSON: {error}")))
}

fn reject_external_uris(json: &Value, key: &str, diagnostics: &mut Vec<Diagnostic>) {
    let Some(items) = json.get(key).and_then(Value::as_array) else {
        return;
    };

    for (index, item) in items.iter().enumerate() {
        let Some(uri) = item.get("uri").and_then(Value::as_str) else {
            continue;
        };
        if uri.starts_with("data:") {
            continue;
        }
        diagnostics.push(
            Diagnostic::new(
                CODE_EXTERNAL_ASSET,
                format!("The model references an external {key} asset."),
            )
            .with_field(format!("{key}[{index}].uri"))
            .with_remedy("Embed buffers and images inside the GLB. External files, file paths, and network URLs are not allowed."),
        );
    }
}

fn animation_names(json: &Value, diagnostics: &mut Vec<Diagnostic>) -> Vec<String> {
    let Some(items) = json.get("animations").and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut names = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for animation in items {
        let Some(name) = animation.get("name").and_then(Value::as_str) else {
            continue;
        };
        if !seen.insert(name.to_string()) {
            diagnostics.push(
                Diagnostic::new(
                    CODE_AMBIGUOUS_CLIP,
                    format!("The model has more than one animation named \"{name}\"."),
                )
                .with_remedy(
                    "Give every animation a unique name, then update the Manifest Clip mappings.",
                ),
            );
        }
        names.push(name.to_string());
    }
    names
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, Diagnostic> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| invalid_glb("The GLB header is truncated."))?;
    Ok(u32::from_le_bytes(slice.try_into().expect("4 bytes")))
}

fn invalid_glb(message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(CODE_INVALID_GLB, message)
        .with_remedy("Export a self-contained binary glTF (.glb) with a unique idle Clip.")
}

#[cfg(test)]
pub(crate) fn encode_glb(json: &str, bin: &[u8]) -> Vec<u8> {
    let json_bytes = pad_to_4(json.as_bytes(), b' ');
    let bin_bytes = pad_to_4(bin, 0);
    let bin_chunk_len = if bin.is_empty() {
        0
    } else {
        8 + bin_bytes.len()
    };
    let total = 12 + 8 + json_bytes.len() + bin_chunk_len;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(GLB_MAGIC);
    out.extend_from_slice(&GLB_VERSION.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(CHUNK_JSON);
    out.extend_from_slice(&json_bytes);
    if !bin.is_empty() {
        out.extend_from_slice(&(bin_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(&bin_bytes);
    }
    out
}

#[cfg(test)]
fn pad_to_4(bytes: &[u8], pad: u8) -> Vec<u8> {
    let mut out = bytes.to_vec();
    while out.len() % 4 != 0 {
        out.push(pad);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::validate::CODE_IDLE_CLIP_MISSING;

    fn idle_gltf(name: &str) -> String {
        format!(
            r#"{{"asset":{{"version":"2.0"}},"animations":[{{"name":"{name}","channels":[],"samplers":[]}}]}}"#
        )
    }

    #[test]
    fn accepts_a_self_contained_glb_with_idle() {
        let bytes = encode_glb(&idle_gltf("Idle"), &[]);
        let names = inspect_glb(&bytes, "Idle").expect("valid glb");
        assert_eq!(names, vec!["Idle"]);
    }

    #[test]
    fn shipped_scout_has_idle_walk_and_talk() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../public/characters/scout/character.glb");
        let bytes =
            std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let names = inspect_glb(&bytes, "idle").expect("valid built-in glb");
        for clip in ["idle", "walk", "talk"] {
            assert!(
                names.iter().any(|name| name == clip),
                "missing {clip} in {names:?}"
            );
        }
    }

    #[test]
    fn rejects_wrong_magic() {
        let error = inspect_glb(b"not a glb file!!!!", "Idle").unwrap_err();
        assert_eq!(error[0].code, CODE_INVALID_GLB);
    }

    #[test]
    fn rejects_external_buffer_uri() {
        let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":4,"uri":"data.bin"}],"animations":[{"name":"Idle","channels":[],"samplers":[]}]}"#;
        let error = inspect_glb(&encode_glb(json, &[]), "Idle").unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_EXTERNAL_ASSET));
    }

    #[test]
    fn allows_data_uri_buffers() {
        let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":4,"uri":"data:application/octet-stream;base64,AAAA"}],"animations":[{"name":"Idle","channels":[],"samplers":[]}]}"#;
        inspect_glb(&encode_glb(json, &[]), "Idle").expect("data uri is embedded");
    }

    #[test]
    fn rejects_duplicate_clip_names() {
        let json = r#"{"asset":{"version":"2.0"},"animations":[{"name":"Idle","channels":[],"samplers":[]},{"name":"Idle","channels":[],"samplers":[]}]}"#;
        let error = inspect_glb(&encode_glb(json, &[]), "Idle").unwrap_err();
        assert!(error.iter().any(|d| d.code == CODE_AMBIGUOUS_CLIP));
    }

    #[test]
    fn rejects_missing_idle_clip() {
        let error = inspect_glb(&encode_glb(&idle_gltf("Wave"), &[]), "Idle").unwrap_err();
        assert_eq!(error[0].code, CODE_IDLE_CLIP_MISSING);
    }

    #[test]
    fn missing_walk_clip_is_not_the_glb_validator_job() {
        inspect_glb(&encode_glb(&idle_gltf("Idle"), &[]), "Idle").expect("idle is enough");
    }
}
