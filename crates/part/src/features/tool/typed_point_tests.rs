// SPDX-License-Identifier: GPL-2.0-only
//! Typed points in the selectors of the part tools (#4405).
use super::*;
use crate::features::{PartFeatureKind, field::FieldBlueprint, registry::spec_for};
use oblikovati_command_core::{CommandToken, InteractiveTool, SelectorKind, ToolLaunchMode};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

fn tool(kind: PartFeatureKind, unit: &str) -> PartInteractiveTool {
    let mut units = UnitsOfMeasure::default();
    units.set_preferred(Dimension::Length, unit).unwrap();
    let sheet = ParameterSheet::new(units);
    PartInteractiveTool::new(
        spec_for(kind),
        ToolLaunchMode::Create,
        BTreeMap::new(),
        sheet,
    )
}

fn enter(tool: &mut PartInteractiveTool, [x, y, z]: [f64; 3], relative: bool) -> Option<String> {
    let typed = CommandCoord {
        x,
        y,
        z,
        relative,
        has_z: true,
    };
    match tool.on_command_token(&CommandToken::Coord(typed)) {
        ToolStepOutcome::Rejected { reason } => Some(reason),
        _ => None,
    }
}

fn points(tool: &PartInteractiveTool, field: &str) -> Vec<[f64; 3]> {
    match tool.commit_values().get(field) {
        Some(PanelValue::Selection(items)) => {
            items.iter().map(|it| point_of_text(it).unwrap()).collect()
        }
        _ => Vec::new(),
    }
}

#[test]
fn a_typed_point_has_the_unit_of_the_document_and_its_full_precision() {
    let third = 1.0 / 3.0;
    for (unit, factor) in [("in", 2.54), ("mm", 0.1), ("cm", 1.0)] {
        let mut curve = tool(PartFeatureKind::CvCurve, unit);
        assert_eq!(enter(&mut curve, [1.0, third, -2.0], false), None);
        assert_eq!(enter(&mut curve, [1.0, 0.0, 0.0], true), None);
        let first = [factor, third * factor, -2.0 * factor];
        let second = [first[0] + factor, first[1], first[2]];
        assert_eq!(points(&curve, "points"), [first, second], "{unit}");
    }
}

#[test]
fn the_selector_with_the_focus_takes_the_point_and_else_the_next_free_one() {
    let mut frame = tool(PartFeatureKind::Ucs, "cm");
    frame.focus_selector(Some("y_point"));
    for x in [1.0, 2.0, 3.0] {
        assert_eq!(enter(&mut frame, [x, 0.0, 0.0], false), None);
    }
    let taken = ["y_point", "origin", "x_point"].map(|field| points(&frame, field)[0][0]);
    assert_eq!(taken, [1.0, 2.0, 3.0]);
    let refusal = enter(&mut frame, [4.0, 0.0, 0.0], false).expect("all fields are full");
    assert!(refusal.contains("expected an entity"), "{refusal}");
}

#[test]
fn a_relative_point_after_an_entity_is_refused() {
    let mut curve = tool(PartFeatureKind::CvCurve, "cm");
    let picked = PanelValue::Selection(vec!["point/4".into()]);
    let _ = curve.on_panel_edit("points", picked);
    let refusal = enter(&mut curve, [1.0, 0.0, 0.0], true).expect("no coordinates");
    assert!(refusal.contains("expected coordinates before it"));
}

fn vertex_fields(tool: &PartInteractiveTool) -> Vec<&'static str> {
    let fields = tool.all_fields().filter_map(|field| match field {
        FieldBlueprint::Selector {
            id,
            kind: SelectorKind::Vertex,
            ..
        } => Some(id),
        _ => None,
    });
    fields.collect()
}

/// A weld, a setback and an associative datum need a vertex that exists.
#[test]
fn each_other_selector_for_vertices_refuses_a_free_point() {
    let mut refused = 0;
    let mut free = 0;
    for &kind in PartFeatureKind::ALL {
        let fields = vertex_fields(&tool(kind, "cm"));
        for field in fields {
            let mut tool = tool(kind, "cm");
            let command = tool.spec.meta.command_id;
            if FREE_POINTS.contains(&(command, field)) {
                free += 1;
                continue;
            }
            tool.focus_selector(Some(field));
            let before = tool.commit_values();
            let refusal = enter(&mut tool, [1.0, 2.0, 3.0], false);
            let refusal = refusal.unwrap_or_else(|| panic!("{command} {field}: a free point"));
            assert!(refusal.contains(command) && refusal.contains("expected an entity"));
            assert_eq!(tool.commit_values(), before);
            refused += 1;
        }
    }
    assert_eq!(free, FREE_POINTS.len(), "each entry names a selector");
    assert!(refused > 5, "found only {refused} other selectors");
}

/// A control vertex can be at the place of the one before it, but an edit point cannot (#4405).
#[test]
fn a_second_edit_point_at_the_same_place_is_ignored() {
    for (kind, count) in [
        (PartFeatureKind::EditPointCurve, 3),
        (PartFeatureKind::CvCurve, 4),
    ] {
        let mut curve = tool(kind, "cm");
        for x in [0.0, 0.0, 2.0, 0.0] {
            assert_eq!(enter(&mut curve, [x, 0.0, 0.0], false), None);
        }
        assert_eq!(points(&curve, "points").len(), count, "{kind:?}");
    }
}
