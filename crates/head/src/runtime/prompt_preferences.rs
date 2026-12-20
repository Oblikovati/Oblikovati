// SPDX-License-Identifier: GPL-2.0-only
//! Profile persistence (`OBK_CONFIG_DIR` / user config dir) and legacy action mapping for
//! declarative prompt frequencies (`#4307`).

use oblikovati_gui::{
    DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
};
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};
use std::path::{Path, PathBuf};

const PROMPT_PREFERENCES_FILE: &str = "prompt-preferences.json";

/// Map a GUI prompt action's prompt kind into its declarative equivalent.
pub(super) const fn map_prompt_kind(prompt: ApplicationPrompt) -> DeclarativePromptKind {
    match prompt {
        ApplicationPrompt::SaveChanges => DeclarativePromptKind::SaveChanges,
        ApplicationPrompt::ExitEnvironment => DeclarativePromptKind::ExitEnvironment,
        ApplicationPrompt::ExistingSectionView => DeclarativePromptKind::ExistingSectionView,
        ApplicationPrompt::DuplicateSketchConstraint => {
            DeclarativePromptKind::DuplicateSketchConstraint
        }
        ApplicationPrompt::OverConstrainedSketch => DeclarativePromptKind::OverConstrainedSketch,
        ApplicationPrompt::RemoveSketchConstraintsOnMove => {
            DeclarativePromptKind::RemoveSketchConstraintsOnMove
        }
    }
}

/// Map a GUI prompt action's frequency into its declarative equivalent.
pub(super) const fn map_prompt_frequency(frequency: PromptFrequency) -> DeclarativePromptFrequency {
    match frequency {
        PromptFrequency::AlwaysShow => DeclarativePromptFrequency::AlwaysShow,
        PromptFrequency::OncePerOperation => DeclarativePromptFrequency::OncePerOperation,
        PromptFrequency::SuppressForSession => DeclarativePromptFrequency::SuppressForSession,
        PromptFrequency::SuppressPermanently => DeclarativePromptFrequency::SuppressPermanently,
    }
}

/// Persist a single durable prompt-frequency update without clobbering prior durable choices.
pub(super) fn persist_prompt_update(
    path: &Path,
    kind: DeclarativePromptKind,
    frequency: DeclarativePromptFrequency,
) -> Result<(), String> {
    if !frequency.is_durable() {
        return Ok(());
    }
    let updated = load_from_path(path)
        .unwrap_or_default()
        .with(kind, frequency);
    save_to_path(path, updated)
}

pub(super) fn load_from_path(path: &Path) -> Option<DeclarativePromptPreferences> {
    let bytes = std::fs::read(path).ok()?;
    let decoded: DeclarativePromptPreferences = serde_json::from_slice(&bytes).ok()?;
    Some(decoded.for_persistence())
}

pub(super) fn save_to_path(path: &Path, prefs: DeclarativePromptPreferences) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            format!(
                "prompt preferences dir '{}': expected writable directory ({e})",
                parent.display()
            )
        })?;
    }
    let durable = prefs.for_persistence();
    let bytes = serde_json::to_vec_pretty(&durable).map_err(|e| {
        format!("prompt preferences value {durable:?}: expected JSON-serializable object ({e})")
    })?;
    std::fs::write(path, bytes).map_err(|e| {
        format!(
            "prompt preferences file '{}': expected writable JSON file ({e})",
            path.display()
        )
    })
}

/// Resolve the native prompt-preferences path (`OBK_CONFIG_DIR` or platform user config dir).
pub(super) fn resolve_native_persist_path() -> Option<PathBuf> {
    resolve_persist_path_from_roots(
        std::env::var_os("OBK_CONFIG_DIR").as_deref().map(Path::new),
        std::env::var_os("HOME").as_deref().map(Path::new),
        std::env::var_os("APPDATA").as_deref().map(Path::new),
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
        return Some(root.join(PROMPT_PREFERENCES_FILE));
    }
    let (base, suffix) = if windows {
        (roaming, "oblikovati")
    } else {
        (home, ".oblikovati")
    };
    base.filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.join(suffix).join(PROMPT_PREFERENCES_FILE))
}
