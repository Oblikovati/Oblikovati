// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Assembly property panels and viewport interaction hooks (#4302).

use super::*;

#[test]
fn all_assembly_panel_kinds_round_trip_command_ids_and_expose_prompts() {
    use oblikovati_command_core::ToolLaunchMode;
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
        assert!(
            spec.sections.iter().any(|s| !s.controls.is_empty()),
            "{kind:?} must have populated controls"
        );
    }
    assert_eq!(AssemblyPanelKind::from_command_id("Assembly.Unknown"), None);
}

#[test]
fn the_fields_of_a_panel_keep_their_items_until_commit_or_cancel() {
    let mut vp = AssemblyViewportInteraction::default();
    assert_eq!(vp.commit(false), None);
    let kind = AssemblyPanelKind::Joint;
    vp.activate(kind);
    let prompt = "Select first and second joint origins";
    assert_eq!(vp.active_prompt(), Some(prompt));
    vp.set_items("origin_one", vec!["occurrence/1/face:0a".into()]);
    vp.set_items("origin_two", vec!["occurrence/2/face:0b".into()]);
    assert_eq!(vp.items("origin_one"), ["occurrence/1/face:0a"]);
    assert_eq!(vp.all_items().count(), 2);

    assert_eq!(
        vp.commit(true),
        Some(AssemblyViewportAction::Commit { kind })
    );
    assert_eq!(vp.active_panel(), Some(kind));
    assert!(vp.items("origin_one").is_empty());

    assert_eq!(vp.cancel(), AssemblyViewportAction::Cancel);
    assert_eq!((vp.active_panel(), vp.active_prompt()), (None, None));
}
