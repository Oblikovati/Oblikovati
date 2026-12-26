// SPDX-License-Identifier: GPL-2.0-only

//! Clicks on the sketch plane give points and entities to the active sketch tool (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{
    CommandLineResult, METHOD_SKETCH_CREATE, METHOD_SKETCH_DIMENSIONS, METHOD_SKETCH_EDIT,
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;

fn start(bench: &mut SketchBench, command: &str) {
    bench
        .workspace
        .start_command_in_repl(command, ToolLaunchMode::Create)
        .expect("tool");
}

fn click(bench: &mut SketchBench, at: [f64; 2]) -> CommandLineResult {
    bench.workspace.pick_with_sketch_tool(at, RADIUS_CM)
}

fn number(row: &Value, field: &str) -> f64 {
    row[field]
        .as_f64()
        .unwrap_or_else(|| panic!("{field} in {row}"))
}

#[test]
fn two_clicks_draw_the_circle_where_the_user_clicked() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Sketch.Circle");
    assert!(click(&mut bench, [2.0, 3.0]).awaiting);
    let done = click(&mut bench, [5.0, 7.0]);
    assert_eq!((done.error.as_str(), done.awaiting), ("", false));
    let circle = &bench.of_kind("circle")[0];
    assert!((number(circle, "radius") - 5.0).abs() < 1e-9, "{circle}");
}

#[test]
fn a_click_near_a_point_uses_that_point() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    start(&mut bench, "Sketch.Line");
    click(&mut bench, [4.05, 0.05]);
    click(&mut bench, [4.0, 6.0]);
    let ended = bench.workspace.escape_command_line();
    assert_eq!(ended.error, "", "Escape keeps the lines of the chain");
    assert_eq!(bench.of_kind("line").len(), 2);
    let added = &bench.of_kind("line")[1];
    assert_eq!(added["points"], json!([[4.0, 0.0], [4.0, 6.0]]));
}

#[test]
fn a_typed_length_applies_to_the_next_line_only() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Sketch.Line");
    click(&mut bench, [0.0, 0.0]);
    bench.type_line("20");
    click(&mut bench, [9.0, 0.0]);
    click(&mut bench, [2.0, 5.0]);
    bench.type_line("");
    let ends: Vec<Value> = bench
        .of_kind("line")
        .iter()
        .map(|row| row["points"].clone())
        .collect();
    let expected = [[[0.0, 0.0], [2.0, 0.0]], [[2.0, 0.0], [2.0, 5.0]]];
    assert_eq!(json!(ends), json!(expected));
}

#[test]
fn clicks_on_lines_select_them_for_a_fillet_and_a_constraint() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    bench.add("line", json!({"points": [[0.0, 0.0], [0.0, 4.0]]}));
    start(&mut bench, "Sketch.Fillet");
    click(&mut bench, [2.0, 0.02]);
    let done = click(&mut bench, [0.02, 2.0]);
    assert_eq!(done.error, "");
    assert_eq!(bench.of_kind("arc").len(), 1);
    // A sloped line is not horizontal already.
    let sloped = bench.add("line", json!({"points": [[1.0, 6.0], [5.0, 7.0]]}));
    start(&mut bench, "Sketch.Horizontal");
    let refused = click(&mut bench, [9.0, 9.0]);
    assert!(!refused.error.is_empty(), "a constraint needs an entity");
    let done = click(&mut bench, [3.0, 6.5]);
    assert_eq!(done.error, "", "horizontal line {sloped}");
}

#[test]
fn a_driven_dimension_measures_a_size_that_is_already_set() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    bench.apply("DIMENSION", &[line]).expect("driving");
    start(&mut bench, "Sketch.Dimension");
    click(&mut bench, [2.0, 0.0]);
    let on = PanelValue::Toggle(true);
    bench.workspace.edit_active_tool_field("driven", on);
    bench.workspace.commit_active_tool(false).expect("driven");
    let body = json!({"sketchIndex": bench.sketch});
    let listed = bench.ok(METHOD_SKETCH_DIMENSIONS, body);
    let driven: Vec<&Value> = listed["dimensions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| &row["driven"])
        .collect();
    assert_eq!(driven, [&json!(false), &json!(true)]);
}

#[test]
fn the_axes_of_the_edited_sketch_follow_its_plane() {
    let mut bench = SketchBench::open();
    let axes = bench.workspace.edited_sketch_axes().expect("xy");
    assert_eq!(axes, [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
    let other = bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "yz"}));
    bench.ok(
        METHOD_SKETCH_EDIT,
        json!({"sketchIndex": other["sketchIndex"]}),
    );
    let axes = bench.workspace.edited_sketch_axes().expect("yz");
    assert_eq!(axes[1][0], 0.0, "the axes of a YZ sketch have no X part");
}

#[test]
fn the_dimension_tool_shows_the_chosen_size_before_the_click_that_places_it() {
    let mut bench = SketchBench::open();
    bench.add("circle", json!({"points": [[0.0, 0.0]], "radius": "20 mm"}));
    start(&mut bench, "Sketch.Dimension");
    assert_eq!(bench.workspace.dimension_preview([5.0, 5.0]), None);
    click(&mut bench, [2.0, 0.0]);
    let shown = |bench: &SketchBench| bench.workspace.dimension_preview([5.0, 5.0]);
    assert_eq!(shown(&bench).expect("diameter").text, "40");
    let radius = PanelValue::Choice("Radius".into());
    bench.workspace.edit_active_tool_field("measure", radius);
    let label = shown(&bench).expect("radius");
    assert_eq!((label.text.as_str(), label.at), ("20", [5.0, 5.0, 0.0]));
    let listed = bench.ok(
        METHOD_SKETCH_DIMENSIONS,
        json!({"sketchIndex": bench.sketch}),
    );
    assert_eq!(
        listed["dimensions"],
        json!([]),
        "the document has no dimension"
    );
}
