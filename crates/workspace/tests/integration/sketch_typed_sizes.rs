// SPDX-License-Identifier: GPL-2.0-only
//! A size that the user types while drawing becomes a dimension of the new geometry (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::{
    types::{OVER_CONSTRAINED_APPLY_DRIVING, OVER_CONSTRAINED_PROMPT},
    wire::*,
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;

fn start(bench: &mut SketchBench, tool: &str) {
    let command = format!("Sketch.{tool}");
    let started = bench
        .workspace
        .start_command_in_repl(&command, ToolLaunchMode::Create);
    started.unwrap_or_else(|cause| panic!("{tool}: {cause}"));
}

fn click(bench: &mut SketchBench, at: [f64; 2]) {
    let picked = bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
    assert_eq!(picked.error, "", "click at {at:?}");
}

fn type_size(bench: &mut SketchBench, id: &str, raw: &str) {
    let text = PanelValue::Expression(raw.into());
    let edited = bench.workspace.edit_active_tool_field(id, text);
    assert_eq!(edited.error, "", "{id} {raw}");
}

/// Click the first position, type the sizes, and click the other positions while the tool needs
/// them. Enter ends a tool that takes more clicks.
fn draw(bench: &mut SketchBench, tool: &str, clicks: &[[f64; 2]], sizes: &[(&str, &str)]) {
    start(bench, tool);
    click(bench, clicks[0]);
    for (id, raw) in sizes {
        type_size(bench, id, raw);
    }
    for at in &clicks[1..] {
        click(bench, *at);
    }
    if bench.workspace.repl().active_tool().is_some() {
        bench.type_line("");
    }
}

fn dimensions(bench: &mut SketchBench) -> Vec<Value> {
    let body = json!({"sketchIndex": bench.sketch});
    let listed = bench.ok(METHOD_SKETCH_DIMENSIONS, body);
    listed["dimensions"].as_array().cloned().unwrap_or_default()
}

/// The kind and the value in millimetres of each dimension.
fn sizes(bench: &mut SketchBench) -> Vec<(String, i64)> {
    let rows = dimensions(bench);
    let read = |row: &Value| {
        let value = row["value"].as_f64().expect("value") * 10.0;
        assert!((value - value.round()).abs() < 1.0e-6, "{row}");
        (
            row["kind"].as_str().expect("kind").into(),
            value.round() as i64,
        )
    };
    rows.iter().map(read).collect()
}

/// The tool, its clicks, the typed sizes, and the dimensions that they make.
type Case<'a> = (
    &'a str,
    &'a [[f64; 2]],
    &'a [(&'a str, &'a str)],
    &'a [(&'a str, i64)],
);

#[test]
fn each_typed_size_of_a_shape_becomes_its_dimension() {
    let two = [[0.0, 0.0], [3.0, 2.0]].as_slice();
    let level = [[0.0, 0.0], [3.0, 0.0]].as_slice();
    let bent = [[0.0, 0.0], [3.0, 0.0], [1.0, 2.0]].as_slice();
    let cases: [Case; 12] = [
        ("Line", level, &[("primary", "40 mm")], &[("distance", 40)]),
        (
            "MidpointLine",
            level,
            &[("primary", "44 mm")],
            &[("distance", 44)],
        ),
        ("Circle", two, &[("primary", "7 mm")], &[("diameter", 7)]),
        (
            "Rectangle",
            two,
            &[("primary", "50 mm"), ("secondary", "20 mm")],
            &[("distance", 50), ("distance", 20)],
        ),
        (
            "Rectangle.Center",
            two,
            &[("secondary", "24 mm")],
            &[("distance", 24)],
        ),
        (
            "Ellipse",
            level,
            &[("primary", "30 mm"), ("secondary", "12 mm")],
            &[("ellipseRadius", 30), ("ellipseMinorRadius", 12)],
        ),
        ("Polygon", level, &[("primary", "15 mm")], &[("radius", 15)]),
        ("Slot", level, &[("secondary", "8 mm")], &[("diameter", 8)]),
        (
            "Slot.Overall",
            level,
            &[("secondary", "8 mm")],
            &[("diameter", 8)],
        ),
        (
            "Slot.CenterPoint",
            level,
            &[("secondary", "8 mm")],
            &[("diameter", 8)],
        ),
        (
            "Slot.Arc",
            bent,
            &[("secondary", "8 mm")],
            &[("diameter", 8)],
        ),
        (
            "Slot.CenterPointArc",
            bent,
            &[("secondary", "8 mm")],
            &[("diameter", 8)],
        ),
    ];
    for (tool, points, fields, expected) in cases {
        let mut bench = SketchBench::open();
        draw(&mut bench, tool, points, fields);
        let expected: Vec<_> = expected
            .iter()
            .map(|(k, v)| ((*k).to_owned(), *v))
            .collect();
        assert_eq!(sizes(&mut bench), expected, "{tool}");
    }
}

#[test]
fn a_shape_without_typed_sizes_has_no_dimension() {
    let picks = [[0.0, 0.0], [3.0, 2.0], [1.0, 3.0]];
    let shapes = [
        ("Line", 2),
        ("Circle", 2),
        ("Rectangle", 2),
        ("Slot", 3),
        ("Rectangle.ThreePoint", 3),
    ];
    for (tool, count) in shapes {
        let mut bench = SketchBench::open();
        draw(&mut bench, tool, &picks[..count], &[]);
        assert_eq!(sizes(&mut bench), [], "{tool}");
    }
}

#[test]
fn each_typed_length_of_a_line_chain_belongs_to_its_line() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Line");
    click(&mut bench, [0.0, 0.0]);
    type_size(&mut bench, "primary", "25 mm");
    click(&mut bench, [1.0, 0.0]);
    click(&mut bench, [2.0, 3.0]);
    type_size(&mut bench, "primary", "18 mm");
    click(&mut bench, [0.0, 3.0]);
    bench.type_line("");
    let expected = [("distance".to_owned(), 25), ("distance".to_owned(), 18)];
    assert_eq!(sizes(&mut bench), expected);
}

#[test]
fn a_typed_expression_stays_live() {
    let mut bench = SketchBench::open();
    let user = json!({"name": "size", "expression": "10 mm"});
    bench.ok(METHOD_PARAMETERS_ADD, user);
    draw(
        &mut bench,
        "Circle",
        &[[0.0, 0.0]],
        &[("primary", "size * 2")],
    );
    assert_eq!(sizes(&mut bench), [("diameter".to_owned(), 20)]);
    let change = json!({"name": "size", "expression": "15 mm"});
    bench.ok(METHOD_PARAMETERS_SET, change);
    assert_eq!(sizes(&mut bench), [("diameter".to_owned(), 30)]);
}

#[test]
fn a_shape_and_its_dimensions_are_one_undo_step() {
    let mut bench = SketchBench::open();
    draw(&mut bench, "Circle", &[[0.0, 0.0]], &[("primary", "7 mm")]);
    bench.workspace.undo(bench.document).expect("undo");
    assert!(bench.of_kind("circle").is_empty());
    assert!(dimensions(&mut bench).is_empty());
}

#[test]
fn the_application_option_turns_the_dimensions_off() {
    let mut bench = SketchBench::open();
    let mut options = bench.workspace.sketch_options().clone();
    options.create_dimensions_on_value_input = false;
    bench
        .workspace
        .set_sketch_options(options)
        .expect("options");
    draw(&mut bench, "Circle", &[[0.0, 0.0]], &[("primary", "7 mm")]);
    assert_eq!(bench.of_kind("circle").len(), 1);
    assert!(dimensions(&mut bench).is_empty());
}

fn over_constrained(behavior: Option<i32>) -> (SketchBench, Result<String, String>) {
    let mut bench = SketchBench::open();
    if let Some(behavior) = behavior {
        bench.change_settings(json!({"overConstrainedBehavior": behavior}));
    }
    // The typed width is a diameter, and the second dimension is the radius of the same arc.
    let level = [[0.0, 0.0], [3.0, 0.0]];
    draw(&mut bench, "Slot", &level, &[("secondary", "8 mm")]);
    let arc = bench.of_kind("arc")[0]["id"].as_u64().expect("id");
    let second = bench.apply("DIM", &[arc]);
    (bench, second)
}

#[test]
fn the_document_setting_decides_about_a_dimension_that_over_constrains() {
    let (mut bench, second) = over_constrained(None);
    second.expect("driven dimension");
    assert_eq!(dimensions(&mut bench)[1]["driven"], true);

    let (mut bench, second) = over_constrained(Some(OVER_CONSTRAINED_APPLY_DRIVING.0));
    second.expect("driving dimension");
    assert_ne!(dimensions(&mut bench)[1]["driven"], true);

    let (mut bench, second) = over_constrained(Some(OVER_CONSTRAINED_PROMPT.0));
    let refused = second.expect_err("warning");
    assert!(refused.contains("over-constrains"), "{refused}");
    assert_eq!(dimensions(&mut bench).len(), 1);
    assert!(bench.workspace.has_refused_dimension());
    let driven = bench.workspace.make_refused_dimension_driven();
    driven.expect("driven dimension");
    assert_eq!(dimensions(&mut bench)[1]["driven"], true);
    assert!(!bench.workspace.has_refused_dimension());
    assert!(bench.workspace.make_refused_dimension_driven().is_err());
}

#[test]
fn a_new_fillet_arc_has_its_radius_as_a_dimension() {
    let mut bench = SketchBench::open();
    draw(&mut bench, "Rectangle", &[[0.0, 0.0], [4.0, 3.0]], &[]);
    start(&mut bench, "Fillet");
    type_size(&mut bench, "primary", "6 mm");
    click(&mut bench, [2.0, 0.0]);
    click(&mut bench, [4.0, 1.5]);
    assert_eq!(sizes(&mut bench), [("radius".to_owned(), 6)]);
}

#[test]
fn the_dimension_list_gives_the_orientation_and_the_text_position() {
    let mut bench = SketchBench::open();
    let sizes = [("primary", "50 mm"), ("secondary", "20 mm")];
    draw(&mut bench, "Rectangle", &[[0.0, 0.0], [3.0, 2.0]], &sizes);
    let move_text = json!({"sketchIndex": bench.sketch, "index": 0, "textPoint": [2.5, -1.0]});
    bench.ok(METHOD_SKETCH_MOVE_DIMENSION, move_text);
    let rows = dimensions(&mut bench);
    assert_eq!(rows[0]["orientation"], "horizontal");
    assert_eq!(rows[0]["textPoint"], json!([2.5, -1.0]));
    assert_eq!(rows[1]["orientation"], "vertical");
}
