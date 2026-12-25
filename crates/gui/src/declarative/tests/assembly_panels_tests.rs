// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Assembly property panels and viewport interaction hooks (#4302).

use super::*;

#[test]
fn all_assembly_panel_kinds_round_trip_command_ids_and_expose_prompts() {
    use oblikovati_command_core::ToolLaunchMode;
    // Simplify has its own window (#4433).
    assert_eq!(AssemblyPanelKind::ALL.len(), 10);
    for &kind in AssemblyPanelKind::ALL {
        assert_eq!(
            AssemblyPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.viewport_prompt().is_empty());
        let spec = kind.default_panel_spec(ToolLaunchMode::Create);
        assert!(!spec.sections.is_empty(), "{kind:?} must have sections");
        // The fields of Edit Feature are the sizes of the feature that the user chooses (#4428).
        let has_controls = spec.sections.iter().any(|s| !s.controls.is_empty());
        let waits_for_feature = kind == AssemblyPanelKind::EditFeature;
        assert_eq!(has_controls, !waits_for_feature, "{kind:?} controls");
    }
    assert_eq!(AssemblyPanelKind::from_command_id("Assembly.Unknown"), None);
}

#[test]
fn the_fields_of_a_panel_keep_their_items_until_commit_or_cancel() {
    let mut vp = AssemblyViewportInteraction::default();
    assert_eq!(vp.commit(false), None);
    let kind = AssemblyPanelKind::Replace;
    vp.activate(kind);
    let prompt = "Select occurrence and replacement component";
    assert_eq!(vp.active_prompt(), Some(prompt));
    vp.set_items("components", vec!["occurrence/1/face:0a".into()]);
    vp.set_items("mirror_plane", vec!["occurrence/2/face:0b".into()]);
    assert_eq!(vp.items("components"), ["occurrence/1/face:0a"]);
    assert_eq!(vp.all_items().count(), 2);

    assert_eq!(
        vp.commit(true),
        Some(AssemblyViewportAction::Commit { kind })
    );
    assert_eq!(vp.active_panel(), Some(kind));
    assert!(vp.items("components").is_empty());

    assert_eq!(vp.cancel(), AssemblyViewportAction::Cancel);
    assert_eq!((vp.active_panel(), vp.active_prompt()), (None, None));
}
