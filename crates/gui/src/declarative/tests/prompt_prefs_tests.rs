// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for workspace authoring-context projection, prompt preferences, and UI scale helpers (#4307).

use super::engine_host_shell::build_workspace_commands_with_prompts;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use oblikovati_api::types::{DOCUMENT_DRAWING, DOCUMENT_PART};
use oblikovati_foundation::{
    ApplicationPrompt as K, PromptFrequency as F, PromptPreferences, UiScaleOptions,
};
use std::collections::BTreeMap;

fn commands_for(
    id: u64,
    kind: oblikovati_api::types::DocumentType,
    sketch: bool,
) -> GuiCommandState {
    let prefs = PromptPreferences::default();
    let docs = Vec::new();
    let storage = BTreeMap::new();
    build_workspace_commands_with_prompts(Some((id, kind)), docs, storage, sketch, prefs)
}

#[test]
fn build_workspace_commands_sets_sketch_part_and_other_authoring_contexts() {
    let sk = commands_for(1, DOCUMENT_PART, true);
    let pt = commands_for(2, DOCUMENT_PART, false);
    let dr = commands_for(3, DOCUMENT_DRAWING, false);
    assert_eq!(sk.authoring, GuiAuthoringContext::Sketch);
    assert_eq!(pt.authoring, GuiAuthoringContext::Part);
    assert_eq!(dr.authoring, GuiAuthoringContext::OtherDocument);
    assert!(dr.drawing_documents.contains_key(&3));
}

#[test]
fn build_workspace_commands_projects_prompts_onto_command_state() {
    let prefs = PromptPreferences::default()
        .with(K::SaveChanges, F::OncePerOperation)
        .with(K::ExitEnvironment, F::SuppressPermanently);
    let cmd =
        build_workspace_commands_with_prompts(None, Vec::new(), BTreeMap::new(), false, prefs);
    assert!(!cmd.prompts.save_changes.suppressed());
    assert!(cmd.prompts.exit_environment.suppressed());
}

#[test]
fn set_ui_scale_factor_clamps_finite_values_and_clears_non_finite() {
    let mut cmd = GuiCommandState::default();
    cmd.set_ui_scale_factor(1.25);
    assert_eq!(cmd.ui_scale.map(UiScaleOptions::font), Some(1.25));
    assert_eq!(cmd.ui_scale.map(UiScaleOptions::icon), Some(1.25));
    cmd.set_ui_scale_factor(5.0);
    assert_eq!(cmd.ui_scale.map(UiScaleOptions::font), Some(2.0));
    assert_eq!(cmd.ui_scale.map(UiScaleOptions::icon), Some(2.5));
    cmd.set_ui_scale_factor(f32::NAN);
    assert_eq!(cmd.ui_scale, None);
}

#[test]
fn shell_action_ui_scale_factor_reads_set_ui_scale_and_ignores_others() {
    let opts = UiScaleOptions::new(1.5, 1.75).unwrap();
    let set = GuiShellAction::SetUiScale(opts);
    assert_eq!(set.ui_scale_factor(), Some(1.75));
    assert_eq!(GuiShellAction::Exit.ui_scale_factor(), None);
}
