// SPDX-License-Identifier: GPL-2.0-only

//! The control polygon of a spline in the open sketch, and what the user can pick on it (#4430).

use crate::sketch_bench::SketchBench;
use serde_json::json;

const RADIUS_CM: f64 = 0.1;
const VERTEX: [f64; 2] = [1.0, 2.0];

/// An open sketch with one control spline and its number.
fn with_spline() -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let points = json!([[0.0, 0.0], VERTEX, [3.0, 2.0], [4.0, 0.0]]);
    let spline = bench.add("controlSpline", json!({"points": points}));
    (bench, spline)
}

fn click(bench: &mut SketchBench, at: [f64; 2]) -> Vec<u64> {
    bench
        .workspace
        .select_sketch_entity_at(at, RADIUS_CM, false);
    bench.workspace.selected_sketch_entities()
}

fn toggle_polygon(bench: &mut SketchBench) -> bool {
    let toggled = bench
        .workspace
        .toggle_selected_cv_spline_polygon_visibility();
    toggled.expect("a selected control spline")
}

#[test]
fn a_vertex_that_goes_out_of_view_is_not_selected_and_not_picked() {
    let (mut bench, spline) = with_spline();
    let vertex = click(&mut bench, VERTEX);
    assert_eq!(vertex.len(), 1);
    assert!(!toggle_polygon(&mut bench));
    assert!(bench.workspace.selected_sketch_entities().is_empty());
    assert!(click(&mut bench, VERTEX).is_empty());
    bench.workspace.select_sketch_entity(spline, false);
    assert!(toggle_polygon(&mut bench));
    assert_eq!(bench.workspace.selected_sketch_entities(), [spline]);
    assert_eq!(click(&mut bench, VERTEX), vertex);
}
