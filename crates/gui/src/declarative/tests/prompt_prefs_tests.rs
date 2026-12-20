// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative prompt preferences and workspace authoring-context projection (#4307).

use super::engine_host_shell::build_workspace_commands;
use super::{
    DeclarativePromptFrequency as F, DeclarativePromptKind as K, DeclarativePromptPreferences,
};
use crate::GuiAuthoringContext;
use oblikovati_api::types::{DOCUMENT_DRAWING, DOCUMENT_PART};
use std::collections::BTreeMap;

#[test]
fn frequency_labels_and_durability_cover_all_four_variants() {
    let cases = [
        (F::AlwaysShow, "Always show this message", true),
        (F::OncePerOperation, "Show once per operation", true),
        (F::SuppressForSession, "Suppress for this session", false),
        (F::SuppressPermanently, "Suppress permanently", true),
    ];
    for (freq, label, durable) in cases {
        assert_eq!(freq.label(), label);
        assert_eq!(freq.is_durable(), durable);
    }
}

#[test]
fn declarative_prompt_preferences_update_and_read_all_six_variants() {
    let updates = [
        (K::SaveChanges, F::OncePerOperation),
        (K::ExitEnvironment, F::SuppressPermanently),
        (K::ExistingSectionView, F::SuppressForSession),
        (K::DuplicateSketchConstraint, F::OncePerOperation),
        (K::OverConstrainedSketch, F::SuppressPermanently),
        (K::RemoveSketchConstraintsOnMove, F::SuppressForSession),
    ];
    let mut prefs = DeclarativePromptPreferences::default();
    for (kind, freq) in updates {
        assert_eq!(prefs.frequency(kind), F::AlwaysShow);
        prefs = prefs.with(kind, freq);
        assert_eq!(prefs.frequency(kind), freq);
    }
}

#[test]
fn for_persistence_strips_session_suppression_across_all_six_variants() {
    let prefs = DeclarativePromptPreferences::default()
        .with(K::SaveChanges, F::SuppressPermanently)
        .with(K::ExitEnvironment, F::SuppressForSession)
        .with(K::ExistingSectionView, F::OncePerOperation)
        .with(K::DuplicateSketchConstraint, F::SuppressForSession)
        .with(K::OverConstrainedSketch, F::SuppressPermanently)
        .with(K::RemoveSketchConstraintsOnMove, F::SuppressForSession);
    let persisted = prefs.for_persistence();
    assert_eq!(persisted.save_changes, F::SuppressPermanently);
    assert_eq!(persisted.exit_environment, F::AlwaysShow);
    assert_eq!(persisted.existing_section_view, F::OncePerOperation);
    assert_eq!(persisted.duplicate_sketch_constraint, F::AlwaysShow);
    assert_eq!(persisted.over_constrained_sketch, F::SuppressPermanently);
    assert_eq!(persisted.remove_sketch_constraints_on_move, F::AlwaysShow);
}

#[test]
fn build_workspace_commands_sets_sketch_part_and_other_authoring_contexts() {
    let sketch =
        build_workspace_commands(Some((1, DOCUMENT_PART)), Vec::new(), BTreeMap::new(), true);
    assert_eq!(sketch.document, Some(1));
    assert_eq!(sketch.authoring, GuiAuthoringContext::Sketch);
    let part =
        build_workspace_commands(Some((2, DOCUMENT_PART)), Vec::new(), BTreeMap::new(), false);
    assert_eq!(part.document, Some(2));
    assert_eq!(part.authoring, GuiAuthoringContext::Part);
    let drawing = build_workspace_commands(
        Some((3, DOCUMENT_DRAWING)),
        Vec::new(),
        BTreeMap::new(),
        false,
    );
    assert_eq!(drawing.document, Some(3));
    assert_eq!(drawing.authoring, GuiAuthoringContext::OtherDocument);
}
