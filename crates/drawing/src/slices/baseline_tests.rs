// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::DrawingBaseViewDefinition;
use oblikovati_api::types::BASE_VIEW_FRONT;

pub(in crate::slices) fn drawing_with_a_view() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let view = DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 0.5, [100.0, 100.0]);
    doc.add_view_definition(0, view.unwrap()).unwrap();
    doc
}

fn placed(doc: &mut DrawingDocument, layout: &BaselineLayout, points: &[[f64; 2]]) -> Vec<String> {
    let models = DrawingModels::default();
    DrawingCommandSlice::place_baseline(doc, &models, layout, [80.0, 90.0], points).unwrap()
}

#[test]
fn the_short_member_is_near_the_view_and_the_origin_gives_no_member() {
    let mut doc = drawing_with_a_view();
    let layout = BaselineLayout {
        view: "VIEW1".into(),
        vertical: true,
        line_mm: [150.0, 95.0],
        ..BaselineLayout::default()
    };
    let points = [[80.0, 110.0], [95.0, 100.0], [120.0, 90.0]];
    let names = placed(&mut doc, &layout, &points);
    assert_eq!(names.len(), 2);
    let dims = doc.dimensions_on_sheet(0);
    let shown: Vec<_> = dims
        .iter()
        .map(|dim| (dim.model_value_mm, dim.text_position_mm))
        .collect();
    assert_eq!(shown, [(20.0, [150.0, 95.0]), (40.0, [158.0, 100.0])]);
    assert!(dims.iter().all(|dim| dim.baseline_set_id.is_none()));
}

#[test]
fn a_set_below_the_view_measures_the_width_and_goes_down() {
    let mut doc = drawing_with_a_view();
    let mut layout = BaselineLayout {
        view: "VIEW1".into(),
        vertical: false,
        line_mm: [100.0, 60.0],
        is_set: true,
        ..BaselineLayout::default()
    };
    let names = placed(&mut doc, &layout, &[[95.0, 100.0], [120.0, 90.0]]);
    layout.joins = names;
    placed(&mut doc, &layout, &[[110.0, 90.0]]);
    let dims = doc.dimensions_on_sheet(0);
    let rows: Vec<_> = dims.iter().map(|dim| dim.text_position_mm[1]).collect();
    assert_eq!(
        rows,
        [60.0, 52.0, 44.0],
        "a later member is on the next line"
    );
    let sets: Vec<_> = dims
        .iter()
        .map(|dim| dim.baseline_set_id.as_deref())
        .collect();
    assert_eq!(sets, [Some("BaselineSet1"); 3]);
}

#[test]
fn points_on_one_level_are_refused() {
    let mut doc = drawing_with_a_view();
    let layout = BaselineLayout {
        view: "VIEW1".into(),
        vertical: true,
        line_mm: [150.0, 95.0],
        ..BaselineLayout::default()
    };
    let models = DrawingModels::default();
    let points = [[120.0, 90.0]];
    let refused =
        DrawingCommandSlice::place_baseline(&mut doc, &models, &layout, [80.0, 90.0], &points);
    let cause = refused.unwrap_err().to_string();
    assert!(cause.contains("away from the origin"), "{cause}");
}
