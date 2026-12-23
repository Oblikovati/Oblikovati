// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Assembly property panels and viewport interaction hooks (#4302).

use super::*;
use oblikovati_command_core::PanelControlSpec;
use oblikovati_foundation::Dimension;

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
fn the_fields_of_a_panel_keep_their_items_until_commit_or_cancel() {
    let mut vp = AssemblyViewportInteraction::default();
    assert_eq!(vp.commit(false), None);
    let kind = AssemblyPanelKind::Constraint;
    vp.activate(kind);
    let prompt = "Select two component geometries to constrain";
    assert_eq!(vp.active_prompt(), Some(prompt));
    vp.set_items("first_ref", vec!["occurrence/1/face:0a".into()]);
    vp.set_items("second_ref", vec!["occurrence/2/face:0b".into()]);
    assert_eq!(vp.items("first_ref"), ["occurrence/1/face:0a"]);
    assert_eq!(vp.all_items().count(), 2);

    assert_eq!(
        vp.commit(true),
        Some(AssemblyViewportAction::Commit { kind })
    );
    assert_eq!(vp.active_panel(), Some(kind));
    assert!(vp.items("first_ref").is_empty());

    assert_eq!(vp.cancel(), AssemblyViewportAction::Cancel);
    assert_eq!((vp.active_panel(), vp.active_prompt()), (None, None));
}

fn constraint_offset(spec: &oblikovati_command_core::PropertyPanelSpec) -> (Dimension, String) {
    let offset = spec.sections[0].controls.iter().find_map(|c| match c {
        PanelControlSpec::QuantityInput {
            id,
            dimension,
            expression,
            ..
        } if id == "offset" => Some((*dimension, expression.clone())),
        _ => None,
    });
    offset.expect("constraint spec must declare an offset quantity")
}

#[test]
fn constraint_offset_is_an_angle_for_angle_constraints_and_a_length_otherwise() {
    use oblikovati_command_core::ToolLaunchMode;
    let angle = AssemblyPanelKind::constraint_panel_spec("Angle", ToolLaunchMode::Create);
    assert_eq!(
        constraint_offset(&angle),
        (Dimension::Angle, "0 deg".into())
    );
    for kind in ["Mate", "Flush", "Tangent", "Insert"] {
        let spec = AssemblyPanelKind::constraint_panel_spec(kind, ToolLaunchMode::Create);
        assert_eq!(constraint_offset(&spec), (Dimension::Length, "0 mm".into()));
    }
    let default = AssemblyPanelKind::Constraint.default_panel_spec(ToolLaunchMode::Create);
    assert_eq!(
        constraint_offset(&default),
        (Dimension::Length, "0 mm".into())
    );
}
