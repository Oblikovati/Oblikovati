// SPDX-License-Identifier: GPL-2.0-only
//! Profile persistence (`OBK_CONFIG_DIR`) and legacy action mapping for declarative prompt
//! frequencies (`#4307`).

use oblikovati_gui::{
    DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
};
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};
use std::path::{Path, PathBuf};

const PROMPT_PREFERENCES_FILE: &str = "prompt-preferences.json";

/// Map a GUI close-prompt action's prompt kind into its declarative equivalent.
pub(super) fn map_prompt_kind(prompt: ApplicationPrompt) -> Option<DeclarativePromptKind> {
    match prompt {
        ApplicationPrompt::SaveChanges => Some(DeclarativePromptKind::SaveChanges),
        ApplicationPrompt::ExitEnvironment => Some(DeclarativePromptKind::ExitEnvironment),
        _ => None,
    }
}

/// Map a GUI close-prompt action's frequency into its declarative equivalent.
pub(super) const fn map_prompt_frequency(frequency: PromptFrequency) -> DeclarativePromptFrequency {
    match frequency {
        PromptFrequency::AlwaysShow => DeclarativePromptFrequency::AlwaysShow,
        PromptFrequency::OncePerOperation => DeclarativePromptFrequency::OncePerOperation,
        PromptFrequency::SuppressForSession => DeclarativePromptFrequency::SuppressForSession,
        PromptFrequency::SuppressPermanently => DeclarativePromptFrequency::SuppressPermanently,
    }
}

/// Load persisted prompt preferences from `OBK_CONFIG_DIR` when configured.
pub(super) fn load_from_env() -> DeclarativePromptPreferences {
    resolve_persist_path()
        .and_then(|path| load_from_path(&path))
        .unwrap_or_default()
}

/// Persist permanent prompt preferences to `OBK_CONFIG_DIR` when configured.
pub(super) fn save_to_env(prefs: DeclarativePromptPreferences) -> Result<(), String> {
    let Some(path) = resolve_persist_path() else {
        return Ok(());
    };
    save_to_path(&path, prefs)
}

pub(super) fn load_from_path(path: &Path) -> Option<DeclarativePromptPreferences> {
    let bytes = std::fs::read(path).ok()?;
    let decoded: DeclarativePromptPreferences = serde_json::from_slice(&bytes).ok()?;
    Some(decoded.for_persistence())
}

pub(super) fn save_to_path(path: &Path, prefs: DeclarativePromptPreferences) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create prompt preferences dir {}: {e}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(&prefs.for_persistence())
        .map_err(|e| format!("encode prompt preferences: {e}"))?;
    std::fs::write(path, bytes)
        .map_err(|e| format!("write prompt preferences {}: {e}", path.display()))
}

fn resolve_persist_path() -> Option<PathBuf> {
    let dir = std::env::var_os("OBK_CONFIG_DIR")?;
    if dir.is_empty() {
        return None;
    }
    Some(PathBuf::from(dir).join(PROMPT_PREFERENCES_FILE))
}
