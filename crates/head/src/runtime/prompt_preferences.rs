// SPDX-License-Identifier: GPL-2.0-only
//! Unified `<config_dir>/options.yaml` persistence for declarative prompt frequencies (`#4307`).

use oblikovati_gui::{
    DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
};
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
/// defaults and surfacing parse or I/O errors with the file path and cause.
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
                "options file '{}': invalid prompts section: {err}",
                path.display()
            )
        })?;
    Ok(loaded.for_persistence())
}

/// Save durable prompt frequencies into `<config_dir>/options.yaml` while preserving other groups.
pub(super) fn save_to_path(path: &Path, prefs: DeclarativePromptPreferences) -> Result<(), String> {
    let mut mapping = read_options_mapping(path)?;
    let section = serde_yaml_ng::to_value(prefs.for_persistence()).map_err(|err| {
        format!(
            "options file '{}': encode prompts failed: {err}",
            path.display()
        )
    })?;
    mapping.insert(Value::String(PROMPTS_KEY.to_owned()), section);
    let encoded = serde_yaml_ng::to_string(&Value::Mapping(mapping)).map_err(|err| {
        format!(
            "options file '{}': encode YAML failed: {err}",
            path.display()
        )
    })?;
    write_options_file(path, encoded.as_bytes())
}

/// Resolve the native `options.yaml` path (`OBK_CONFIG_DIR` or platform user config dir).
pub(super) fn resolve_native_persist_path() -> Option<PathBuf> {
    let explicit = std::env::var_os("OBK_CONFIG_DIR");
    let home = std::env::var_os("HOME");
    let roaming = std::env::var_os("APPDATA");
    resolve_persist_path_from_roots(
        explicit.as_deref().map(Path::new),
        home.as_deref().map(Path::new),
        roaming.as_deref().map(Path::new),
        cfg!(windows),
    )
}

pub(super) fn resolve_persist_path_from_roots(
    explicit: Option<&Path>,
    home: Option<&Path>,
    roaming: Option<&Path>,
    windows: bool,
) -> Option<PathBuf> {
    if let Some(root) = explicit.filter(|p| !p.as_os_str().is_empty()) {
        return Some(root.join(OPTIONS_FILE_NAME));
    }
    let (base, subdir) = if windows {
        (roaming, "oblikovati")
    } else {
        (home, ".oblikovati")
    };
    let root = base.filter(|p| !p.as_os_str().is_empty())?;
    Some(root.join(subdir).join(OPTIONS_FILE_NAME))
}

fn read_options_mapping(path: &Path) -> Result<Mapping, String> {
    let raw = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Mapping::new()),
        Err(err) => {
            return Err(format!(
                "options file '{}': read failed: {err}",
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
            "options file '{}': parse YAML failed: {err}",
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

fn write_options_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|err| {
            format!(
                "options file '{}': create parent dir failed: {err}",
                path.display()
            )
        })?;
    }
    let tmp = path.with_extension("yaml.tmp");
    std::fs::write(&tmp, bytes)
        .map_err(|err| format!("options file '{}': write failed: {err}", path.display()))?;
    std::fs::rename(&tmp, path)
        .map_err(|err| format!("options file '{}': replace failed: {err}", path.display()))
}
