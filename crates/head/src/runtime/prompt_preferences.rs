// SPDX-License-Identifier: GPL-2.0-only
//! Unified `<config_dir>/options.yaml` persistence and legacy prompt-action mapping for
//! declarative prompt frequencies (`#4307`).

use oblikovati_gui::{
    DeclarativePromptFrequency, DeclarativePromptKind, DeclarativePromptPreferences,
    GuiCommandState,
};
use oblikovati_model::application_prompts::{
    ApplicationPrompt, PromptFrequency, PromptPreferenceAccess, PromptPreferences,
};
use oblikovati_persistence::{
    application_options::ApplicationPreferenceFile, theme_preferences::NativeThemePreferenceFiles,
    user_config::user_config_directory,
};
use std::path::{Path, PathBuf};

const OPTIONS_FILE_NAME: &str = "options.yaml";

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

/// Map a declarative prompt frequency into the legacy GUI command-state representation.
const fn to_legacy_frequency(frequency: DeclarativePromptFrequency) -> PromptFrequency {
    match frequency {
        DeclarativePromptFrequency::AlwaysShow => PromptFrequency::AlwaysShow,
        DeclarativePromptFrequency::OncePerOperation => PromptFrequency::OncePerOperation,
        DeclarativePromptFrequency::SuppressForSession => PromptFrequency::SuppressForSession,
        DeclarativePromptFrequency::SuppressPermanently => PromptFrequency::SuppressPermanently,
    }
}

const fn from_legacy_preferences(legacy: PromptPreferences) -> DeclarativePromptPreferences {
    DeclarativePromptPreferences {
        save_changes: map_prompt_frequency(legacy.save_changes),
        exit_environment: map_prompt_frequency(legacy.exit_environment),
        existing_section_view: map_prompt_frequency(legacy.existing_section_view),
        duplicate_sketch_constraint: map_prompt_frequency(legacy.duplicate_sketch_constraint),
        over_constrained_sketch: map_prompt_frequency(legacy.over_constrained_sketch),
        remove_sketch_constraints_on_move: map_prompt_frequency(
            legacy.remove_sketch_constraints_on_move,
        ),
    }
}

const fn to_legacy_preferences(prefs: DeclarativePromptPreferences) -> PromptPreferences {
    PromptPreferences {
        save_changes: to_legacy_frequency(prefs.save_changes),
        exit_environment: to_legacy_frequency(prefs.exit_environment),
        existing_section_view: to_legacy_frequency(prefs.existing_section_view),
        duplicate_sketch_constraint: to_legacy_frequency(prefs.duplicate_sketch_constraint),
        over_constrained_sketch: to_legacy_frequency(prefs.over_constrained_sketch),
        remove_sketch_constraints_on_move: to_legacy_frequency(
            prefs.remove_sketch_constraints_on_move,
        ),
    }
}

/// Project all six declarative prompt frequencies onto `GuiCommandState::prompts`.
pub(super) fn apply_declarative_prompts(
    commands: &mut GuiCommandState,
    prompts: DeclarativePromptPreferences,
) {
    let legacy = to_legacy_preferences(prompts);
    commands.prompts.save_changes = legacy.save_changes;
    commands.prompts.exit_environment = legacy.exit_environment;
    commands.prompts.existing_section_view = legacy.existing_section_view;
    commands.prompts.duplicate_sketch_constraint = legacy.duplicate_sketch_constraint;
    commands.prompts.over_constrained_sketch = legacy.over_constrained_sketch;
    commands.prompts.remove_sketch_constraints_on_move = legacy.remove_sketch_constraints_on_move;
}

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

/// Load prompt frequencies from `<config_dir>/options.yaml`, treating a missing file as defaults
/// and surfacing parse or I/O errors with the path and cause.
pub(super) fn load_from_path(path: &Path) -> Result<DeclarativePromptPreferences, String> {
    let file = ApplicationPreferenceFile::load(path, NativeThemePreferenceFiles)
        .map_err(|err| err.to_string())?;
    let loaded = from_legacy_preferences(file.prompt_preferences());
    Ok(loaded.for_persistence())
}

/// Save durable prompt frequencies into `<config_dir>/options.yaml` while preserving other groups.
pub(super) fn save_to_path(path: &Path, prefs: DeclarativePromptPreferences) -> Result<(), String> {
    let mut file = ApplicationPreferenceFile::load(path, NativeThemePreferenceFiles)
        .map_err(|err| err.to_string())?;
    let legacy = to_legacy_preferences(prefs.for_persistence());
    file.save_prompts(legacy).map_err(|err| err.to_string())
}

/// Resolve the native `options.yaml` path (`OBK_CONFIG_DIR` or platform user config dir).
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
    match user_config_directory(explicit, home, roaming, windows) {
        Ok(dir) => Some(dir.join(OPTIONS_FILE_NAME)),
        Err(_) => None,
    }
}
