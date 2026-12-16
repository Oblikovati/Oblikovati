// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Assembly property panels and viewport interaction hooks (#4302).

use super::*;

#[test]
fn all_assembly_panel_kinds_round_trip_command_ids_and_expose_prompts() {
    use oblikovati_command_core::ToolLaunchMode;
    assert_eq!(AssemblyPanelKind::ALL.len(), 14);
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
fn assembly_viewport_interaction_handles_picks_commit_apply_and_cancel() {
    let mut vp = AssemblyViewportInteraction::default();
    assert_eq!(
        vp.handle_occurrence_pick(1, "face:0"),
        AssemblyViewportAction::SelectOccurrence { occurrence_id: 1 }
    );
    assert_eq!(vp.selected_occurrence(), Some(1));
    assert_eq!(vp.commit(false), None);

    vp.activate(AssemblyPanelKind::Constraint);
    assert_eq!(vp.active_panel(), Some(AssemblyPanelKind::Constraint));
    assert_eq!(
        vp.active_prompt(),
        Some("Select two component geometries to constrain")
    );
    assert_eq!(
        vp.handle_occurrence_pick(1, "face:0"),
        AssemblyViewportAction::PickGeometry {
            kind: AssemblyPanelKind::Constraint,
            occurrence_id: 1,
            entity: "face:0".into(),
        }
    );
    assert_eq!(
        vp.handle_occurrence_pick(2, "face:1"),
        AssemblyViewportAction::PickGeometry {
            kind: AssemblyPanelKind::Constraint,
            occurrence_id: 2,
            entity: "face:1".into(),
        }
    );
    assert_eq!(vp.picks().len(), 2);

    assert_eq!(
        vp.commit(true),
        Some(AssemblyViewportAction::Commit {
            kind: AssemblyPanelKind::Constraint,
            picks: vec![(1, "face:0".into()), (2, "face:1".into())],
        })
    );
    assert_eq!(vp.active_panel(), Some(AssemblyPanelKind::Constraint));
    assert!(vp.picks().is_empty());

    assert_eq!(vp.cancel(), AssemblyViewportAction::Cancel);
    assert_eq!(vp.active_panel(), None);
    assert_eq!(vp.active_prompt(), None);
}
