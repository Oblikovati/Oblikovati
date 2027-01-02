// SPDX-License-Identifier: GPL-2.0-only

use crate::{ApplicationPrompt as P, PromptFrequency as F, PromptPreferences};

#[test]
fn frequency_labels_durability_and_suppression_cover_all_variants() {
    let cases = [
        (F::AlwaysShow, "Always show this message", true, false),
        (F::OncePerOperation, "Show once per operation", true, false),
        (
            F::SuppressForSession,
            "Suppress for this session",
            false,
            true,
        ),
        (F::SuppressPermanently, "Suppress permanently", true, true),
    ];
    for (freq, label, durable, suppressed) in cases {
        assert_eq!(freq.label(), label);
        assert_eq!(freq.durable(), durable);
        assert_eq!(freq.suppressed(), suppressed);
    }
}

#[test]
fn prompt_preferences_update_read_and_validate_all_prompts() {
    let mut prefs = PromptPreferences::default();
    for prompt in P::ALL {
        assert_eq!(prefs.frequency(prompt), F::AlwaysShow);
        prefs = prefs.with(prompt, F::OncePerOperation);
        assert_eq!(prefs.frequency(prompt), F::OncePerOperation);
    }
    assert!(prefs.validate_stored().is_ok());
    let session = prefs.with(P::ExitEnvironment, F::SuppressForSession);
    assert!(session.validate_stored().is_err());
}

#[test]
fn for_persistence_strips_session_only_across_all_prompts() {
    let prefs = PromptPreferences::default()
        .with(P::SaveChanges, F::SuppressPermanently)
        .with(P::ExitEnvironment, F::SuppressForSession)
        .with(P::ExistingSectionView, F::OncePerOperation)
        .with(P::DuplicateSketchConstraint, F::SuppressForSession)
        .with(P::OverConstrainedSketch, F::SuppressPermanently)
        .with(P::RemoveSketchConstraintsOnMove, F::SuppressForSession)
        .with(P::UpdateCenterOfGravity, F::SuppressForSession)
        .with(P::RelaxSketchDimensions, F::SuppressForSession);
    let persisted = prefs.for_persistence();
    assert_eq!(persisted.save_changes, F::SuppressPermanently);
    assert_eq!(persisted.exit_environment, F::AlwaysShow);
    assert_eq!(persisted.existing_section_view, F::OncePerOperation);
    assert_eq!(persisted.duplicate_sketch_constraint, F::AlwaysShow);
    assert_eq!(persisted.over_constrained_sketch, F::SuppressPermanently);
    assert_eq!(persisted.remove_sketch_constraints_on_move, F::AlwaysShow);
    assert_eq!(persisted.update_center_of_gravity, F::AlwaysShow);
    assert_eq!(persisted.relax_sketch_dimensions, F::AlwaysShow);
    assert!(persisted.validate_stored().is_ok());
}
