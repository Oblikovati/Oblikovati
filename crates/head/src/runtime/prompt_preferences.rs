// SPDX-License-Identifier: GPL-2.0-only
//! Unified `<config_dir>/options.yaml` persistence for application prompt frequencies (`#4307`).

use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};
use oblikovati_workspace::NativeDocumentFiles;
use serde::{Serialize, de::DeserializeOwned};
use serde_yaml_ng::{Mapping, Value};
use std::fmt::Debug;
use std::io;
use std::path::{Path, PathBuf};

const OPTIONS_FILE_NAME: &str = "options.yaml";
const PROMPTS_KEY: &str = "prompts";

/// Persist a single durable prompt-frequency update into `<config_dir>/options.yaml`.
pub(super) fn persist_prompt_update(
    path: &Path,
    kind: ApplicationPrompt,
    frequency: PromptFrequency,
) -> Result<(), String> {
    if !frequency.durable() {
        return Ok(());
    }
    let updated = load_from_path(path)?.with(kind, frequency);
    save_to_path(path, updated)
}

/// Load prompt frequencies from `<config_dir>/options.yaml`, treating a missing or empty file as
/// defaults and rejecting session-only or malformed entries with path, value, and expected shape.
pub(super) fn load_from_path(path: &Path) -> Result<PromptPreferences, String> {
    let loaded: PromptPreferences = load_section(path, PROMPTS_KEY)?.unwrap_or_default();
    loaded
        .validate_stored()
        .map_err(|err| format!("options file '{}': {err}", path.display()))?;
    Ok(loaded)
}

/// Save durable prompt frequencies into `<config_dir>/options.yaml` while preserving other groups.
pub(super) fn save_to_path(path: &Path, prefs: PromptPreferences) -> Result<(), String> {
    save_section(path, PROMPTS_KEY, &prefs.for_persistence())
}

/// Read one group of the options file; `None` when the file does not have it.
pub(super) fn load_section<T: DeserializeOwned>(
    path: &Path,
    key: &str,
) -> Result<Option<T>, String> {
    let mapping = read_options_mapping(path)?;
    let stored = mapping.get(Value::String(key.to_owned()));
    let Some(section) = stored.filter(|section| !section.is_null()) else {
        return Ok(None);
    };
    let read = serde_yaml_ng::from_value(section.clone());
    read.map(Some).map_err(|err| {
        format!(
            "options file '{}' {key} section {section:?}: expected its stored shape ({err})",
            path.display()
        )
    })
}

/// Replace one group of the options file; the other groups stay as they are.
pub(super) fn save_section<T: Serialize + Debug>(
    path: &Path,
    key: &str,
    section: &T,
) -> Result<(), String> {
    let mut mapping = read_options_mapping(path)?;
    let value = serde_yaml_ng::to_value(section);
    let encoded = value.and_then(|value| {
        mapping.insert(Value::String(key.to_owned()), value);
        serde_yaml_ng::to_string(&Value::Mapping(mapping))
    });
    let encoded = encoded.map_err(|err| {
        format!(
            "options file '{}' {key} {section:?}: expected YAML-serializable options ({err})",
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
