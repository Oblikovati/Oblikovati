// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Part feature and datum panel metadata and interaction state (#4305).

use super::*;

#[test]
fn all_part_panel_kinds_round_trip_command_ids_and_expose_prompts() {
    assert_eq!(PartPanelKind::ALL.len(), 36);
    for &kind in PartPanelKind::ALL {
        assert_eq!(
            PartPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        if let Some(slice_id) = kind.slice_command_id() {
            assert_eq!(PartPanelKind::from_command_id(slice_id), Some(kind));
        }
        assert!(!kind.title().is_empty());
        assert!(!kind.viewport_prompt().is_empty());
    }
    assert_eq!(PartPanelKind::from_command_id("Part.Unknown"), None);
}

#[test]
fn part_panel_interaction_tracks_activation_prompt_and_cancel() {
    let mut state = PartPanelInteraction::default();
    assert_eq!(state.active_panel(), None);
    assert_eq!(state.active_prompt(), None);

    state.activate(PartPanelKind::Extrude);
    assert_eq!(state.active_panel(), Some(PartPanelKind::Extrude));
    assert_eq!(
        state.active_prompt(),
        Some("Select closed sketch profile to extrude")
    );

    assert_eq!(state.cancel(), Some(PartPanelKind::Extrude));
    assert_eq!(state.active_panel(), None);
    assert_eq!(state.active_prompt(), None);
}
