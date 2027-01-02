// SPDX-License-Identifier: GPL-2.0-only
use super::super::test_pattern_support::{grid_values, sheet, sketch, values};
use super::*;
use crate::slices::SketchToolKind;

const REACH: f64 = 0.1;

fn click(values: &PanelValues, at: [f64; 2]) -> PanelValues {
    click_with(SketchToolKind::CircularPattern, values, at)
}

fn click_with(kind: SketchToolKind, values: &PanelValues, at: [f64; 2]) -> PanelValues {
    let tool = SketchToolSlice::new(kind);
    let changed = tool.pattern_pick(values, (at, REACH), &sketch(), &sheet());
    changed.expect("a pattern").into_iter().collect()
}

fn selection(picks: &[&str]) -> PanelValue {
    PanelValue::Selection(picks.iter().map(|pick| (*pick).into()).collect())
}

fn text(text: &str) -> PanelValue {
    PanelValue::Text(text.into())
}

#[test]
fn a_click_on_a_curve_selects_it_and_the_next_click_removes_it() {
    let picked = click(&PanelValues::new(), [4.5, 0.0]);
    assert_eq!(picked, [("entities".into(), selection(&["7"]))].into());
    let removed = click(&picked, [4.5, 0.0]);
    assert_eq!(removed, [("entities".into(), selection(&[]))].into());
}

#[test]
fn the_first_point_after_the_geometry_is_the_axis() {
    let geometry = click(&PanelValues::new(), [4.5, 0.0]);
    let axis = click(&geometry, [1.02, 0.0]);
    assert_eq!(axis["points"], selection(&["#5"]));
    let origin = click(&geometry, [0.03, -0.02]);
    assert_eq!(origin["points"], selection(&["0 cm,0 cm"]), "exact origin");
    assert!(click(&geometry, [2.0, 1.0]).is_empty(), "a free place");
}

#[test]
fn axis_replaces_the_axis_and_then_the_clicks_select_geometry() {
    let picked = click(&values(&[("picking", "pattern_axis")]), [-4.0, -3.0]);
    assert_eq!(picked["points"], selection(&["#1"]));
    assert_eq!(picked["picking"], text(""));
}

#[test]
fn boundary_takes_the_region_around_the_click() {
    let wants = values(&[("picking", "pattern_boundary")]);
    let PanelValue::Text(region) = click(&wants, [0.5, 0.5])[REGION].clone() else {
        panic!("expected a text");
    };
    assert!(region.contains("Polygon"), "{region}");
    assert!(click(&wants, [9.0, 9.0]).is_empty(), "no region is there");
}

#[test]
fn suppress_leaves_out_a_copy_and_then_restores_it() {
    let half_turn = [
        ("sides", "5"),
        ("primary", "180 deg"),
        ("picking", "pattern_suppress"),
    ];
    let left_out = click(&values(&half_turn), [-4.5, 0.0]);
    assert_eq!(left_out, [(SUPPRESSED.into(), text("4"))].into());
    let mut without = values(&half_turn);
    without.extend(left_out);
    assert_eq!(click(&without, [-4.5, 0.0])[SUPPRESSED], text(""));
    assert!(click(&without, [4.5, 0.0]).is_empty(), "the seed stays");
}

const GRID: SketchToolKind = SketchToolKind::RectangularPattern;

/// The lower side goes to the right, and the upper side was drawn to the left.
#[test]
fn a_direction_does_not_depend_on_the_first_end_of_its_line() {
    let wants = grid_values(&[("picking", "pattern_direction2")]);
    for at in [[0.0, -3.0], [0.0, 3.0]] {
        let picked = click_with(GRID, &wants, at);
        assert_eq!(picked["direction2"], text("1,0"), "{at:?}");
    }
    assert_eq!(
        click_with(GRID, &wants, [-4.0, 1.0])["direction2"],
        text("0,1")
    );
    assert!(click_with(GRID, &wants, [4.5, 0.0]).is_empty(), "a circle");
}

/// A second click on a region keeps it (pattern-rectangular-31).
#[test]
fn a_region_is_in_the_boundary_one_time() {
    let mut wants = values(&[("picking", "pattern_boundary")]);
    let first = click(&wants, [0.5, 0.5]);
    wants.insert(REGION.into(), first[REGION].clone());
    let again = click(&wants, [-1.0, 0.5]);
    assert_eq!(again, [("picking".into(), text(""))].into());
}

/// Only a point of the seed moves with the copies (pattern-rectangular-24).
#[test]
fn the_base_point_of_a_grid_is_a_point_of_its_seed() {
    let wants = grid_values(&[
        ("picking", "pattern_base_points"),
        (REGION, "[]"),
        ("inclusion", "Include Base Points"),
    ]);
    assert!(click_with(GRID, &wants, [1.0, 0.0]).is_empty());
    assert_eq!(
        click_with(GRID, &wants, [4.0, 0.0])[BASE],
        text("4 cm,0 cm")
    );
}

#[test]
fn a_copy_of_a_grid_has_a_column_and_a_row() {
    let wants = grid_values(&[("direction2", "0,1"), ("picking", "pattern_suppress")]);
    let left_out = click_with(GRID, &wants, [5.5, 1.0]);
    assert_eq!(left_out, [(SUPPRESSED.into(), text("1:1"))].into());
}

/// The center of the seed can be at the sketch origin or at a different point.
#[test]
fn the_base_point_of_the_seed_is_found_below_a_different_point() {
    let mut sketch = sketch();
    let [other, center, circle] = [29, 30, 31].map(SketchEntityId);
    for id in [other, center] {
        sketch.add_defining_point(id, [0.0, 0.0]).unwrap();
    }
    sketch.add_circle(circle, center, 0.5).unwrap();
    let mut wants = grid_values(&[("picking", "pattern_base_points"), (REGION, "[]")]);
    wants.insert("inclusion".into(), text("Include Base Points"));
    wants.insert("entities".into(), PanelValue::Selection(vec!["31".into()]));
    let tool = SketchToolSlice::new(GRID);
    let picked = tool.pattern_pick(&wants, ([0.0, 0.0], 0.1), &sketch, &sheet());
    let picked: PanelValues = picked.unwrap().into_iter().collect();
    assert_eq!(picked[BASE], text("0 cm,0 cm"));
}
