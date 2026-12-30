// SPDX-License-Identifier: GPL-2.0-only
//! Tangent arcs in the Line tool, and the copy option of Rotate and Scale (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::{Value, json};

fn positions(row: &Value) -> Vec<[f64; 2]> {
    serde_json::from_value(row["points"].clone()).expect("points")
}

fn has_point(row: &Value, at: [f64; 2]) -> bool {
    let near = |point: &[f64; 2]| (point[0] - at[0]).hypot(point[1] - at[1]) < 1.0e-9;
    positions(row).iter().any(near)
}

fn relations(bench: &mut SketchBench) -> Vec<String> {
    let body = json!({"sketchIndex": bench.sketch});
    let listed = bench.ok(METHOD_SKETCH_CONSTRAINTS, body);
    let rows = listed["constraints"]
        .as_array()
        .expect("constraints")
        .iter();
    let kinds = rows.map(|row| row["kind"].as_str().expect("kind").to_owned());
    kinds.filter(|kind| kind != "ground").collect()
}

#[test]
fn a_chain_changes_to_tangent_arcs_and_back_to_lines() {
    let mut bench = SketchBench::open();
    // Line to the right, half circle up, line back to the left, half circle to the start.
    bench.type_line("LINE 0,0 40,0 Arc 40,20 0,20 Arc 0,0");
    bench.type_line("");
    let (lines, arcs) = (bench.of_kind("line"), bench.of_kind("arc"));
    assert_eq!((lines.len(), arcs.len()), (2, 2));
    assert!(has_point(&arcs[0], [4.0, 1.0]), "{}", arcs[0]);
    assert!(has_point(&arcs[1], [0.0, 1.0]), "{}", arcs[1]);
    for arc in &arcs {
        assert!((arc["radius"].as_f64().unwrap() - 1.0).abs() < 1.0e-9);
    }
    // The typed lines are exactly horizontal, thus they get this relation too. Each segment goes
    // into the sketch at once, thus the relations have the order of the segments.
    assert_eq!(
        relations(&mut bench),
        ["horizontal", "tangent", "horizontal", "tangent"]
    );
    let regions = bench.ok(METHOD_SKETCH_PROFILES, json!({"sketchIndex": bench.sketch}));
    let area = regions["profiles"][0]["area"].as_f64().expect("area");
    assert!((area - 8.0 - std::f64::consts::PI).abs() < 1.0e-9, "{area}");
}

#[test]
fn an_arc_can_continue_an_arc() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 10,0 Arc 20,10 Arc 30,20");
    bench.type_line("");
    let arcs = bench.of_kind("arc");
    // The first arc ends in the direction Y, thus the second one bends back to X.
    assert!(has_point(&arcs[0], [1.0, 1.0]), "{}", arcs[0]);
    assert!(has_point(&arcs[1], [3.0, 1.0]), "{}", arcs[1]);
}

#[test]
fn mouse_lines_after_an_arc_still_get_their_relations() {
    let mut bench = SketchBench::open();
    let line = ToolLaunchMode::Create;
    bench
        .workspace
        .start_command_in_repl("Sketch.Line", line)
        .expect("tool");
    for at in [[0.0, 0.0], [4.0, 0.05]] {
        assert_eq!(bench.workspace.pick_with_sketch_tool(at, 0.01).error, "");
    }
    bench.type_line("Arc");
    for at in [[4.0, 2.0], [1.0, 2.05]] {
        assert_eq!(bench.workspace.pick_with_sketch_tool(at, 0.01).error, "");
    }
    bench.type_line("");
    // Each segment goes into the sketch at once, thus the relations have the order of the clicks.
    assert_eq!(
        relations(&mut bench),
        ["horizontal", "tangent", "horizontal"]
    );
    let last = &bench.of_kind("line")[1];
    assert!(has_point(last, [1.0, 2.0]), "{last}");
}

#[test]
fn an_arc_without_a_segment_before_it_is_refused() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 Arc");
    let refused = bench.workspace.submit_command_line("10,10").error;
    assert!(
        refused.contains("a line before the tangent arc"),
        "{refused}"
    );
    bench.type_line("Line");
    bench.type_line("10,10");
    bench.type_line("");
    assert_eq!(bench.of_kind("line").len(), 1);
}

/// Run a word on a line from (1, 0) to (2, 0) with the copy option on or off.
fn run_on_line(word: &str, copy: bool, values: &str) -> Vec<Vec<[f64; 2]>> {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[1, 0], [2, 0]]}));
    bench.type_line(word);
    let ids = PanelValue::Selection(vec![line.to_string()]);
    bench.workspace.edit_active_tool_field("entities", ids);
    if copy {
        bench.type_line("Copy");
    }
    bench.type_line(values);
    bench.of_kind("line").iter().map(positions).collect()
}

fn assert_lines(actual: &[Vec<[f64; 2]>], expected: &[[[f64; 2]; 2]]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?}");
    let ends = actual.iter().flatten().zip(expected.iter().flatten());
    for (at, wanted) in ends {
        let miss = (at[0] - wanted[0]).hypot(at[1] - wanted[1]);
        assert!(miss < 1.0e-9, "{actual:?} != {expected:?}");
    }
}

#[test]
fn rotate_and_scale_can_leave_the_selection_and_change_a_copy() {
    let source = [[1.0, 0.0], [2.0, 0.0]];
    let turned = [[0.0, 1.0], [0.0, 2.0]];
    let scaled = [[3.0, 0.0], [6.0, 0.0]];
    assert_lines(&run_on_line("ROTATE", false, "90 0,0"), &[turned]);
    assert_lines(&run_on_line("ROTATE", true, "90 0,0"), &[source, turned]);
    assert_lines(&run_on_line("SCALE", false, "3 0,0"), &[scaled]);
    assert_lines(&run_on_line("SCALE", true, "3 0,0"), &[source, scaled]);
}

#[test]
fn move_can_leave_the_selection_and_shift_a_copy() {
    let source = [[1.0, 0.0], [2.0, 0.0]];
    let shifted = [[2.0, 0.0], [3.0, 0.0]];
    assert_lines(&run_on_line("MOVE", false, "0,0 10,0"), &[shifted]);
    assert_lines(&run_on_line("MOVE", true, "0,0 10,0"), &[source, shifted]);
}

/// The clipboard has the geometry as it was at the copy, and each paste is one undo step (#4430).
#[test]
fn copied_geometry_goes_to_each_paste_place_as_one_undo_step() {
    let mut bench = SketchBench::open();
    let refused = bench.workspace.paste_sketch_geometry([0.0; 2]);
    let refused = refused.expect_err("nothing was copied").to_string();
    assert!(
        refused.contains("expected copied sketch geometry"),
        "{refused}"
    );
    let line = bench.add("line", json!({"points": [[1, 0], [2, 0]]}));
    let middle = bench.workspace.middle_of_sketch_entities(&[line]);
    assert_eq!(middle, Some([1.5, 0.0]));
    let copied = bench.workspace.copy_sketch_geometry(&[line], [1.0, 0.0]);
    copied.expect("a copy");
    for place in [[0.0, 3.0], [0.0, 5.0]] {
        let made = bench.workspace.paste_sketch_geometry(place);
        assert_eq!(made.expect("a paste").len(), 1);
    }
    let lines: Vec<_> = bench.of_kind("line").iter().map(positions).collect();
    let source = [[1.0, 0.0], [2.0, 0.0]];
    let pasted = [[0.0, 3.0], [1.0, 3.0]];
    assert_lines(&lines, &[source, pasted, [[0.0, 5.0], [1.0, 5.0]]]);
    let part = bench.workspace.active_document().expect("the part").id();
    bench.workspace.undo(part).expect("undo");
    assert_eq!(bench.of_kind("line").len(), 2);
}

/// The middle of a round curve is its center, and of a spline the middle of its points.
#[test]
fn the_middle_of_a_selection_uses_all_its_points() {
    let mut bench = SketchBench::open();
    let circle = bench.add("circle", json!({"points": [[4, 1]], "radius": "2 cm"}));
    let spline = bench.add("spline", json!({"points": [[0, 0], [1, 4], [2, 0]]}));
    let middle = |ids: &[u64]| bench.workspace.middle_of_sketch_entities(ids);
    assert_eq!(middle(&[circle]), Some([4.0, 1.0]));
    assert_eq!(middle(&[spline]), Some([1.0, 2.0]));
    assert_eq!(middle(&[999]), None);
}
