// SPDX-License-Identifier: GPL-2.0-only
//! The sketch commands of the Command Window make real geometry in the open sketch (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::json;

#[test]
fn a_typed_line_goes_into_the_open_sketch_as_one_undo_step() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 10,0");
    bench.type_line("");
    let lines = bench.of_kind("line");
    assert_eq!(lines.len(), 1);
    bench.workspace.undo(bench.document).expect("undo");
    assert!(bench.of_kind("line").is_empty());
}

#[test]
fn a_tool_uses_the_open_sketch_and_not_the_last_one() {
    let mut bench = SketchBench::open();
    let other = bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "xz"}));
    bench.type_line("CIRCLE 0,0 5");
    assert_eq!(bench.of_kind("circle").len(), 1);
    bench.sketch = other["sketchIndex"].as_i64().unwrap();
    assert!(bench.of_kind("circle").is_empty());
}

#[test]
fn a_tool_without_an_open_sketch_is_refused_and_keeps_its_input() {
    let mut bench = SketchBench::new();
    let refused = bench.workspace.submit_command_line("LINE 0,0 10,0");
    assert!(refused.error.contains("open sketch"), "{}", refused.error);
    let tool = bench.workspace.repl().active_tool().expect("active tool");
    let start = PanelValue::Selection(vec!["0,0".into()]);
    assert_eq!(tool.commit_values().get("points"), Some(&start));
    assert!(bench.of_kind("line").is_empty());
}

#[test]
fn contract_tools_change_the_selected_entities() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 10,0");
    bench.type_line("");
    let line = bench.of_kind("line")[0]["id"].as_u64().unwrap();
    bench
        .workspace
        .start_command_in_repl("Sketch.Copy", ToolLaunchMode::Create)
        .expect("copy");
    let ids = PanelValue::Selection(vec![line.to_string()]);
    bench.workspace.edit_active_tool_field("entities", ids);
    bench.type_line("0,0");
    bench.type_line("0,20");
    assert_eq!(bench.of_kind("line").len(), 2);
}

#[test]
fn a_constraint_applies_to_the_selected_entities() {
    let mut bench = SketchBench::open();
    let first = bench.add("line", json!({"points": [[0.0, 0.0], [0.4, 0.0]]}));
    let second = bench.add("line", json!({"points": [[0.0, 0.2], [0.4, 0.3]]}));
    bench
        .apply("GCPARALLEL", &[first, second])
        .expect("parallel");
    let status = json!({"sketchIndex": bench.sketch});
    let listed = bench.ok(METHOD_SKETCH_CONSTRAINTS, status);
    let row = listed["constraints"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(row["kind"], "parallel");
    let again = bench.apply("GCPARALLEL", &[first, second]).unwrap_err();
    assert!(again.contains("already exists"), "{again}");
}

#[test]
fn a_dimension_without_a_value_keeps_the_measured_size() {
    let mut bench = SketchBench::open();
    let circle = bench.add(
        "circle",
        json!({"points": [[0.1, 0.1]], "radius": "2.5 cm"}),
    );
    bench.apply("DIM", &[circle]).expect("dimension");
    let listed = bench.ok(
        METHOD_SKETCH_DIMENSIONS,
        json!({"sketchIndex": bench.sketch}),
    );
    let row = &listed["dimensions"][0];
    assert_eq!(row["kind"], "diameter");
    assert!(
        (row["value"].as_f64().unwrap() - 5.0).abs() < 1.0e-9,
        "{row}"
    );
}
