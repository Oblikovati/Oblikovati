// SPDX-License-Identifier: GPL-2.0-only
//! Rotate and the dimensions that its result changes (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{METHOD_PARAMETERS_LIST, METHOD_SKETCH_ADD_DIMENSION};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A free line, and its horizontal distance of 20 mm from a second line.
fn dimensioned() -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let (line, ends) = bench.add_with_points("line", json!({"points": [[3, 1], [5, 1]]}));
    let (_, others) = bench.add_with_points("line", json!({"points": [[7, 1], [8, 1]]}));
    let size = json!({"sketchIndex": bench.sketch, "kind": "distance",
        "entities": [ends[1], others[0]], "expression": "20 mm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, size);
    (bench, line)
}

fn rotate(bench: &mut SketchBench, line: u64, policies: [&str; 2]) -> String {
    bench.type_line("ROTATE");
    let ids = PanelValue::Selection(vec![line.to_string()]);
    bench.workspace.edit_active_tool_field("entities", ids);
    for (field, policy) in ["dimensions", "relations"].into_iter().zip(policies) {
        let choice = PanelValue::Choice(policy.into());
        let edited = bench.workspace.edit_active_tool_field(field, choice);
        assert_eq!(edited.error, "", "{field}");
    }
    bench.workspace.submit_command_line("90 30,10").error
}

/// The text of the first parameter, in millimeters.
fn first_parameter(bench: &mut SketchBench) -> String {
    let listed: Value = bench.ok(METHOD_PARAMETERS_LIST, json!({}));
    let row = &listed["parameters"][0];
    row["value"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn always_gives_the_dimension_the_measured_value() {
    let (mut bench, line) = dimensioned();
    assert_eq!(rotate(&mut bench, line, ["Always", "Always"]), "");
    let turned = bench.of_kind("line")[0]["points"].clone();
    let turned: [[f64; 2]; 2] = serde_json::from_value(turned).expect("two ends");
    assert!(
        (turned[1][0] - 3.0).hypot(turned[1][1] - 3.0) < 1.0e-6,
        "{turned:?}"
    );
    // From (3, 3) to (7, 1), in centimeters: the square root of 20.
    assert_eq!(first_parameter(&mut bench), "44.72136 mm");
}

#[test]
fn never_keeps_the_dimension_and_refuses_the_rotation() {
    let (mut bench, line) = dimensioned();
    let refused = rotate(&mut bench, line, ["Never", "Always"]);
    assert!(
        refused.contains("a relation or a dimension holds it"),
        "{refused}"
    );
    assert_eq!(first_parameter(&mut bench), "20 mm");
}
