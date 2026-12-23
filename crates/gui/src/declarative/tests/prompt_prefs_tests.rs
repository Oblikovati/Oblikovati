// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for workspace authoring-context projection, prompt preferences, and UI scale helpers (#4307).

use super::engine_host_shell::build_workspace_commands_with_prompts;
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_api::types::{DOCUMENT_DRAWING, DOCUMENT_PART};
use oblikovati_foundation::{ApplicationPrompt as K, PromptFrequency as F, PromptPreferences};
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
    // Only the host knows the sheets; the shell must not invent one.
    assert!(dr.drawing_documents.is_empty());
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
