// SPDX-License-Identifier: GPL-2.0-only
//! Measure reads the open sketch and does not change it (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::ToolLaunchMode;
use serde_json::json;

/// A line of 40 mm and a circle with the radius 5 mm.
fn bench() -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    bench.add("circle", json!({"points": [[2.0, 3.0]], "radius": "5 mm"}));
    (bench, line)
}

fn report(bench: &mut SketchBench) -> Vec<String> {
    bench.workspace.sketch_measure_report().expect("report")
}

fn pick(bench: &mut SketchBench, at: [f64; 2]) {
    assert!(bench.workspace.pick_for_sketch_measure(at, 0.05));
}

#[test]
fn measure_reads_the_selection_and_then_the_clicks() {
    let (mut bench, line) = bench();
    bench.workspace.select_sketch_entity(line, false);
    bench.workspace.start_sketch_measure().expect("measure");
    let length = "Length 40.000 mm".to_owned();
    assert_eq!(report(&mut bench), ["Selection 1: Curve", &length]);
    pick(&mut bench, [2.5, 3.0]);
    let both = report(&mut bench);
    assert!(both.contains(&"Radius 5.000 mm".into()), "{both:?}");
    assert!(
        both.contains(&"Minimum Distance 25.000 mm".into()),
        "{both:?}"
    );
    assert_eq!(bench.workspace.selected_sketch_entities().len(), 2);
    pick(&mut bench, [2.0, 0.0]);
    let middle = [
        "Selection 1: Middle Point",
        "Point (20.000, 0.000, 0.000) mm",
    ];
    assert_eq!(report(&mut bench), middle, "a third item starts again");
    pick(&mut bench, [1.5, 1.5]);
    assert_eq!(report(&mut bench), [""; 0], "a click on nothing");
    bench.workspace.clear_sketch_measure();
    assert!(bench.workspace.sketch_measure_runs());
    assert!(report(&mut bench).is_empty());
    assert!(bench.workspace.end_sketch_measure());
    assert!(!bench.workspace.end_sketch_measure());
}

#[test]
fn the_report_follows_an_edit_and_the_units_of_the_document() {
    let (mut bench, line) = bench();
    bench.workspace.select_sketch_entity(line, false);
    bench.workspace.start_sketch_measure().expect("measure");
    let size = json!({"sketchIndex": bench.sketch, "kind": "distance",
        "entities": [line], "expression": "60 mm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, size);
    assert_eq!(report(&mut bench)[1], "Length 60.000 mm");
    bench.ok(METHOD_DOCUMENTS_SET_UNITS, json!({"lengthUnit": "cm"}));
    assert_eq!(report(&mut bench)[1], "Length 6.000 cm");
}

#[test]
fn a_tool_or_a_closed_sketch_ends_measure() {
    let (mut bench, _) = bench();
    bench.workspace.start_sketch_measure().expect("measure");
    let line = bench
        .workspace
        .start_command_in_repl("Sketch.Line", ToolLaunchMode::Create);
    line.expect("line");
    assert!(!bench.workspace.pick_for_sketch_measure([0.0; 2], 0.1));
    assert!(report(&mut bench).is_empty());
    let mut closed = SketchBench::new();
    let refused = closed.workspace.start_sketch_measure().unwrap_err();
    assert!(refused.to_string().contains("open 2D sketch"), "{refused}");
}
