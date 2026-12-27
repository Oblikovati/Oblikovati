// SPDX-License-Identifier: GPL-2.0-only
//! Changes of a set with the lengths 30, 60 and 80 mm below a view at 1:2 (#4434).

use super::*;
use crate::{models::DrawingModels, slices::baseline::tests::drawing_with_a_view};

const ORIGIN: [f64; 2] = [80.0, 90.0];

fn drawing_with_a_set() -> (DrawingDocument, Vec<String>) {
    let mut doc = drawing_with_a_view();
    let layout = BaselineLayout {
        view: "VIEW1".into(),
        vertical: false,
        line_mm: [100.0, 60.0],
        is_set: true,
        ..BaselineLayout::default()
    };
    let points = [[95.0, 100.0], [110.0, 90.0], [120.0, 90.0]];
    let models = DrawingModels::default();
    let names =
        DrawingCommandSlice::place_baseline(&mut doc, &models, &layout, ORIGIN, &points).unwrap();
    (doc, names)
}

/// The value, the start and the line of each dimension, in the order of their names.
fn shown(doc: &DrawingDocument) -> Vec<(f64, f64, f64)> {
    let dims = doc.dimensions_on_sheet(0);
    let row = |dim: &&DrawingDimensionDefinition| {
        let (from, text) = (dim.anchor_start_mm[0], dim.text_position_mm[1]);
        (dim.model_value_mm, from, text)
    };
    dims.iter().map(row).collect()
}

#[test]
fn a_new_origin_changes_the_lengths_and_the_lines() {
    let (mut doc, names) = drawing_with_a_set();
    assert_eq!(
        shown(&doc),
        [(30.0, 80.0, 60.0), (60.0, 80.0, 52.0), (80.0, 80.0, 44.0)]
    );
    DrawingCommandSlice::make_baseline_origin(&mut doc, &names[1]).unwrap();
    let expected = [
        (30.0, 110.0, 52.0),
        (60.0, 110.0, 44.0),
        (20.0, 110.0, 60.0),
    ];
    assert_eq!(shown(&doc), expected);
}

#[test]
fn a_detached_member_stays_and_the_set_does_not_change_it() {
    let (mut doc, names) = drawing_with_a_set();
    DrawingCommandSlice::detach_baseline_member(&mut doc, &names[0]).unwrap();
    assert_eq!(doc.dimensions_on_sheet(0).len(), 3);
    let (layout, origin) = DrawingCommandSlice::baseline_layout(&doc, &names[1]).unwrap();
    assert_eq!((layout.joins.as_slice(), origin), (&names[1..], ORIGIN));
    assert!(DrawingCommandSlice::baseline_layout(&doc, &names[0]).is_none());
    let refused = DrawingCommandSlice::arrange_baseline_set(&mut doc, &names[0]);
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("a member of a set")
    );
}

#[test]
fn arrange_closes_the_gap_of_a_deleted_member() {
    let (mut doc, names) = drawing_with_a_set();
    doc.delete_drawing_dimension(0, &names[1]).unwrap();
    DrawingCommandSlice::arrange_baseline_set(&mut doc, &names[0]).unwrap();
    assert_eq!(shown(&doc), [(30.0, 80.0, 60.0), (80.0, 80.0, 52.0)]);
}

#[test]
fn display_fields_go_to_all_members_and_a_different_field_is_refused() {
    let (mut doc, names) = drawing_with_a_set();
    let fields = [
        ("precision", PanelValue::Choice("0".into())),
        ("first_inside", PanelValue::Toggle(false)),
    ];
    DrawingCommandSlice::show_baseline_set(&mut doc, &names[2], &fields).unwrap();
    let dims = doc.dimensions_on_sheet(0);
    let is_changed = |dim: &&DrawingDimensionDefinition| {
        dim.precision == Some(0) && !dim.first_arrowhead_inside && dim.second_arrowhead_inside
    };
    assert!(dims.iter().all(is_changed));
    let text = [("text", PanelValue::Text("X".into()))];
    assert!(DrawingCommandSlice::show_baseline_set(&mut doc, &names[2], &text).is_err());
}

#[test]
fn the_outline_of_a_member_is_the_outline_of_its_set() {
    let (doc, names) = drawing_with_a_set();
    let lines = DrawingCommandSlice::dimension_outlines(&doc, &names[0]);
    assert_eq!(lines.len(), 3);
    assert_eq!(
        lines[0],
        [ORIGIN, [80.0, 60.0], [95.0, 60.0], [95.0, 100.0]]
    );
}
