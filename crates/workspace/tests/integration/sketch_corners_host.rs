// SPDX-License-Identifier: GPL-2.0-only
//! Fillet and chamfer of `sketch.addEntity`, and the second distance of the tool (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

/// Two lines that meet at the origin: one along X, one along Y.
fn corner() -> (SketchBench, [u64; 2]) {
    let mut bench = SketchBench::open();
    let lines = [json!([[0, 0], [4, 0]]), json!([[0, 0], [0, 4]])];
    let lines = lines.map(|points| bench.add("line", json!({"points": points})));
    (bench, lines)
}

fn ends(bench: &mut SketchBench, id: u64) -> Vec<[f64; 2]> {
    let rows = bench.entities();
    let row = rows.iter().find(|row| row["id"] == id).expect("entity");
    serde_json::from_value(row["points"].clone()).expect("points")
}

fn assert_ends(actual: &[[f64; 2]], expected: [[f64; 2]; 2]) {
    for point in expected {
        let near = |at: &[f64; 2]| (at[0] - point[0]).hypot(at[1] - point[1]) < 1.0e-9;
        assert!(
            actual.iter().any(near),
            "{actual:?} has no end at {point:?}"
        );
    }
}

fn blend(bench: &mut SketchBench, fields: Value) -> Result<Value, String> {
    let mut body = json!({"sketchIndex": bench.sketch});
    for (key, value) in fields.as_object().expect("fields") {
        body[key] = value.clone();
    }
    bench.call(METHOD_SKETCH_ADD_ENTITY, body)
}

#[test]
fn a_chamfer_uses_the_first_distance_also_as_the_second_when_it_is_empty() {
    for (second, along_y) in [("", 1.0), ("20 mm", 2.0)] {
        let (mut bench, lines) = corner();
        let chamfer = json!({
            "kind": "chamfer", "entityRefs": lines, "radius": "10 mm", "distance2": second,
        });
        let made = blend(&mut bench, chamfer).expect("chamfer");
        let made = made["entityId"].as_u64().expect("id");
        assert_ends(&ends(&mut bench, made), [[1.0, 0.0], [0.0, along_y]]);
    }
}

#[test]
fn a_fillet_keeps_the_parameter_of_its_radius() {
    let (mut bench, lines) = corner();
    let size = json!({"name": "round", "expression": "5 mm"});
    bench.ok(METHOD_PARAMETERS_ADD, size);
    let fillet = json!({"kind": "fillet", "entityRefs": lines, "radius": "round"});
    let made = blend(&mut bench, fillet).expect("fillet");
    assert_eq!(made["pointIds"].as_array().map(Vec::len), Some(3));
    let change = json!({"name": "round", "expression": "8 mm"});
    bench.ok(METHOD_PARAMETERS_SET, change);
    let radius = bench.of_kind("arc")[0]["radius"].as_f64().expect("radius");
    assert!((radius - 0.8).abs() < 1.0e-7, "{radius}");
}

#[test]
fn a_corner_without_two_lines_or_with_a_size_it_cannot_keep_is_refused() {
    let (mut bench, lines) = corner();
    let size = json!({"name": "cut", "expression": "5 mm"});
    bench.ok(METHOD_PARAMETERS_ADD, size);
    let before = bench.entities();
    let one = json!({"kind": "chamfer", "entityRefs": [lines[0]], "radius": "5 mm"});
    let linked = json!({"kind": "chamfer", "entityRefs": lines, "radius": "cut"});
    for (fields, expected) in [(one, "entityRefs"), (linked, "cannot keep the parameter")] {
        let refused = blend(&mut bench, fields).expect_err("a refusal");
        assert!(refused.contains(expected), "{refused}");
    }
    assert_eq!(bench.entities(), before);
}

#[test]
fn the_chamfer_tool_takes_a_second_distance() {
    let (mut bench, lines) = corner();
    bench.type_line("CHAMFER");
    for (field, value) in [("primary", "10 mm"), ("secondary", "20 mm")] {
        let value = oblikovati_command_core::PanelValue::Expression(value.into());
        let changed = bench.workspace.edit_active_tool_field(field, value);
        assert_eq!(changed.error, "");
    }
    let picks = lines.iter().map(u64::to_string).collect();
    let picks = oblikovati_command_core::PanelValue::Selection(picks);
    bench.workspace.edit_active_tool_field("entities", picks);
    bench.workspace.commit_active_tool(false).expect("commit");
    let blend = bench.entities().last().expect("blend")["id"].clone();
    let blend = blend.as_u64().expect("id");
    assert_ends(&ends(&mut bench, blend), [[1.0, 0.0], [0.0, 2.0]]);
}
