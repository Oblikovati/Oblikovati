// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative 3D Sketch tool panels and interaction state (#4303).

use super::*;
use oblikovati_command_core::ToolLaunchMode;

#[path = "sketch3d_transform_bar_tests.rs"]
mod transform_bar;

#[test]
fn all_17_sketch3d_panel_kinds_round_trip_command_ids_and_build_specs() {
    assert_eq!(Sketch3DPanelKind::ALL.len(), 17);
    for &kind in Sketch3DPanelKind::ALL {
        assert_eq!(
            Sketch3DPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.prompt().is_empty());
        let create_spec = kind.panel_spec(ToolLaunchMode::Create);
        assert_eq!(create_spec.command_id, kind.command_id());
        assert_eq!(create_spec.title, kind.title());
        assert!(!create_spec.sections.is_empty());
        assert!(!create_spec.sections[0].controls.is_empty());

        let edit_spec = kind.panel_spec(ToolLaunchMode::Edit {
            target_id: oblikovati_foundation::FeatureId::new(1).expect("id"),
        });
        assert_eq!(edit_spec.title, format!("Edit {}", kind.title()));
    }
    assert_eq!(Sketch3DPanelKind::from_command_id("Sketch3D.Unknown"), None);
}

#[test]
fn sketch3d_panel_command_aliases_and_interaction_lifecycle_work() {
    assert_eq!(
        Sketch3DPanelKind::from_command_id("Sketch3D.Helix"),
        Some(Sketch3DPanelKind::HelicalCurve)
    );
    assert_eq!(
        Sketch3DPanelKind::from_command_id("Sketch3D.Include"),
        Some(Sketch3DPanelKind::IncludeGeometry)
    );
    assert_eq!(
        Sketch3DPanelKind::from_command_id("Sketch3D.Smooth"),
        Some(Sketch3DPanelKind::SmoothG2)
    );
    assert_eq!(
        Sketch3DPanelKind::from_command_id("Sketch3D.SurfaceCurve"),
        Some(Sketch3DPanelKind::CurveOnFace)
    );

    let mut state = Sketch3DPanelInteraction::default();
    assert_eq!(state.active_panel(), None);
    assert!(!state.cancel());

    state.activate(Sketch3DPanelKind::EquationCurve);
    assert_eq!(state.active_panel(), Some(Sketch3DPanelKind::EquationCurve));
    assert_eq!(
        state.active_prompt(),
        Some(Sketch3DPanelKind::EquationCurve.prompt())
    );

    assert!(state.cancel());
    assert_eq!(state.active_panel(), None);
    assert_eq!(state.active_prompt(), None);
}
