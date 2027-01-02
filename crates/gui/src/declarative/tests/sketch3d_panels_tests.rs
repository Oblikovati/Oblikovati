// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative 3D Sketch tool panels and interaction state (#4303).

use super::*;
use oblikovati_command_core::ToolLaunchMode;

#[path = "sketch3d_transform_bar_tests.rs"]
mod transform_bar;

#[test]
fn each_sketch3d_panel_kind_round_trips_its_command_id_and_builds_specs() {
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

/// The fields stay at the top, because the user needs them first.
#[test]
fn only_intersection_curve_has_a_picture_and_it_is_below_the_fields() {
    let mut ctx = panel_tests::small_context();
    let mut place = |kind: Sketch3DPanelKind, label: &str| {
        let mut panel = GenericPropertyPanel::default();
        panel.open(kind.panel_spec(ToolLaunchMode::Create));
        panel_tests::draw_once(&mut panel, &mut ctx);
        let widgets = panel_tests::draw_once(&mut panel, &mut ctx);
        let found = widgets.iter().find(|it| it.label.starts_with(label));
        found.map(|it| it.bounds)
    };
    let picture = "Intersecting geometry illustration";
    let crossing = Sketch3DPanelKind::IntersectionCurve;
    let shown = place(crossing, picture).expect("the picture");
    let field = place(crossing, "2").expect("the second field");
    assert!(shown[1] >= field[3], "{shown:?} below {field:?}");
    assert!(place(Sketch3DPanelKind::ProjectToSurface, picture).is_none());
}

#[test]
fn the_mirror_palette_applies_only_with_geometry_and_a_plane_and_ends_with_done() {
    let mut spec = Sketch3DPanelKind::Mirror.panel_spec(ToolLaunchMode::Create);
    let actions = spec.actions;
    assert!(actions.can_apply && !actions.can_ok);
    assert_eq!(actions.cancel_label, "Done");
    for field in 0..2 {
        assert!(!spec.is_valid(), "{field} of 2 fields has a selection");
        let control = &mut spec.sections[0].controls[field];
        let oblikovati_command_core::PanelControlSpec::Selector { selected_count, .. } = control
        else {
            panic!("expected a selection field, got {control:?}");
        };
        *selected_count = 1;
    }
    assert!(spec.is_valid());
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
