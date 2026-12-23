// SPDX-License-Identifier: GPL-2.0-only

//! The Curvature Comb command on the selected curves of a sketch (#4424).

use crate::sketch_bench::SketchBench;
use oblikovati_command_core::SketchOverlayPalette;
use serde_json::json;

const RADIUS_CM: f64 = 0.1;
const ON_CIRCLE: [f64; 2] = [2.0, 0.0];
const ON_LINE: [f64; 2] = [2.0, 5.0];

fn circle_and_line() -> SketchBench {
    let mut bench = SketchBench::open();
    bench.add("circle", json!({"points": [[0.0, 0.0]], "radius": "20 mm"}));
    bench.add("line", json!({"points": [[0.0, 50.0], [40.0, 50.0]]}));
    bench
}

fn select(bench: &mut SketchBench, at: [f64; 2]) {
    let workspace = &mut bench.workspace;
    workspace.select_sketch_entity_at(at, RADIUS_CM, false);
}

fn strokes(bench: &mut SketchBench) -> usize {
    let shown = bench.workspace.active_display_snapshot().expect("display");
    let sketches = shown
        .expect("an active part")
        .sketches
        .expect("sketches of a part");
    let batch = sketches.sample(0.01, &SketchOverlayPalette::default());
    let batch = batch.expect("strokes");
    assert!(batch.declines.is_empty(), "{:?}", batch.declines);
    batch.items.len()
}

#[test]
fn the_comb_of_a_selected_curve_comes_and_goes() {
    let mut bench = circle_and_line();
    let plain = strokes(&mut bench);
    select(&mut bench, ON_CIRCLE);
    let status = bench.workspace.toggle_curvature_combs().expect("comb");
    assert_eq!(status, "Curvature comb on 1 curve(s): on");
    assert_eq!(strokes(&mut bench), plain + 1);
    let status = bench.workspace.toggle_curvature_combs().expect("no comb");
    assert_eq!(status, "Curvature comb on 1 curve(s): off");
    assert_eq!(strokes(&mut bench), plain);
}

#[test]
fn the_command_without_a_selection_hides_all_combs() {
    let mut bench = circle_and_line();
    let plain = strokes(&mut bench);
    select(&mut bench, ON_CIRCLE);
    bench.workspace.toggle_curvature_combs().expect("comb");
    select(&mut bench, [9.0, 9.0]);
    let status = bench.workspace.toggle_curvature_combs().expect("all off");
    assert_eq!(status, "Curvature combs: off");
    assert_eq!(strokes(&mut bench), plain);
    let cause = bench.workspace.toggle_curvature_combs().unwrap_err();
    assert!(
        cause.to_string().contains("selected sketch curve"),
        "{cause}"
    );
}

#[test]
fn a_line_has_no_comb() {
    let mut bench = circle_and_line();
    select(&mut bench, ON_LINE);
    let cause = bench.workspace.toggle_curvature_combs().unwrap_err();
    assert!(cause.to_string().contains("a circle, an arc"), "{cause}");
}
