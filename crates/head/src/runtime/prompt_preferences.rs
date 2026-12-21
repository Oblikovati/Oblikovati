// SPDX-License-Identifier: GPL-2.0-only
//! Unified `<config_dir>/options.yaml` persistence for declarative prompt frequencies (`#4307`).

use oblikovati_gui::{
    DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
};
use oblikovati_workspace::NativeDocumentFiles;
use serde_yaml_ng::{Mapping, Value};
use std::io;
use std::path::{Path, PathBuf};

const OPTIONS_FILE_NAME: &str = "options.yaml";
const PROMPTS_KEY: &str = "prompts";

/// Persist a single durable prompt-frequency update into `<config_dir>/options.yaml`.
pub(super) fn persist_prompt_update(
    path: &Path,
    kind: DeclarativePromptKind,
    frequency: DeclarativePromptFrequency,
) -> Result<(), String> {
    if !frequency.is_durable() {
        return Ok(());
    }
    let updated = load_from_path(path)?.with(kind, frequency);
    save_to_path(path, updated)
}

/// Load prompt frequencies from `<config_dir>/options.yaml`, treating a missing or empty file as
/// defaults and rejecting session-only or malformed entries with path, value, and expected shape.
pub(super) fn load_from_path(path: &Path) -> Result<DeclarativePromptPreferences, String> {
    let mapping = read_options_mapping(path)?;
    let key = Value::String(PROMPTS_KEY.to_owned());
    let Some(section) = mapping.get(&key) else {
        return Ok(DeclarativePromptPreferences::default());
    };
    if section.is_null() {
        return Ok(DeclarativePromptPreferences::default());
    }
    let loaded: DeclarativePromptPreferences =
        serde_yaml_ng::from_value(section.clone()).map_err(|err| {
            format!(
                "options file '{}' prompts section {section:?}: expected a mapping of prompt names to durable frequencies ({err})",
                path.display()
            )
        })?;
    validate_stored_prompts(path, loaded)
}

fn validate_stored_prompts(
    path: &Path,
    prefs: DeclarativePromptPreferences,
) -> Result<DeclarativePromptPreferences, String> {
    for kind in DeclarativePromptKind::ALL {
        let freq = prefs.frequency(kind);
        if !freq.is_durable() {
            return Err(format!(
                "options file '{}' prompt {kind:?} has value {freq:?}: expected a durable frequency (always_show, once_per_operation, or suppress_permanently)",
                path.display()
            ));
        }
    }
    Ok(prefs)
}

/// Save durable prompt frequencies into `<config_dir>/options.yaml` while preserving other groups.
pub(super) fn save_to_path(path: &Path, prefs: DeclarativePromptPreferences) -> Result<(), String> {
    let mut mapping = read_options_mapping(path)?;
    let durable = prefs.for_persistence();
    let section = serde_yaml_ng::to_value(durable).map_err(|err| {
        format!(
            "options file '{}' prompts {durable:?}: expected YAML-serializable prompt preferences ({err})",
            path.display()
        )
    })?;
    mapping.insert(Value::String(PROMPTS_KEY.to_owned()), section);
    let encoded = serde_yaml_ng::to_string(&Value::Mapping(mapping)).map_err(|err| {
        format!(
            "options file '{}': expected YAML-serializable options mapping ({err})",
            path.display()
        )
    })?;
    NativeDocumentFiles::write_atomic_creating_parents(path, encoded.as_bytes())
}

/// Resolve the native `options.yaml` path (`OBK_CONFIG_DIR` or platform user config dir).
pub(super) fn resolve_native_persist_path() -> Option<PathBuf> {
    let explicit = std::env::var_os("OBK_CONFIG_DIR");
    let home = std::env::var_os("HOME");
    let roaming = std::env::var_os("APPDATA");
    NativeDocumentFiles::user_config_file(
        explicit.as_deref().map(Path::new),
        home.as_deref().map(Path::new),
        roaming.as_deref().map(Path::new),
        cfg!(windows),
        OPTIONS_FILE_NAME,
    )
    .ok()
}

fn read_options_mapping(path: &Path) -> Result<Mapping, String> {
    let raw = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Mapping::new()),
        Err(err) => {
            return Err(format!(
                "options file '{}': expected a readable UTF-8 YAML file ({err})",
                path.display()
            ));
        }
    };
    if raw.trim().is_empty() {
        return Ok(Mapping::new());
    }
    parse_options_mapping(path, &raw)
}

fn parse_options_mapping(path: &Path, raw: &str) -> Result<Mapping, String> {
    let parsed: Value = serde_yaml_ng::from_str(raw).map_err(|err| {
        format!(
            "options file '{}' content {raw:?}: expected a valid YAML mapping ({err})",
            path.display()
        )
    })?;
    match parsed {
        Value::Null => Ok(Mapping::new()),
        Value::Mapping(map) => Ok(map),
        other => Err(format!(
            "options file '{}': got {other:?}, expected a YAML mapping",
            path.display()
        )),
    }
}
