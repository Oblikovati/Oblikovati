// SPDX-License-Identifier: GPL-2.0-only
use super::super::test_pattern_support::{sheet, sketch, values};
use super::*;
use crate::slices::SketchToolKind;

const REACH: f64 = 0.1;

fn click(values: &PanelValues, at: [f64; 2]) -> PanelValues {
    let tool = SketchToolSlice::new(SketchToolKind::CircularPattern);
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
