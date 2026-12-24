// SPDX-License-Identifier: GPL-2.0-only
//! A tool that aims with its second pick asks for one step at a time: length and angle, and then
//! the width (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_workspace::SketchPickCheck;
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;
const ORIGIN: [f64; 2] = [0.0, 0.0];
const NEAR: [f64; 2] = [1.0, 0.2];
const ABOVE: [f64; 2] = [0.0, 3.0];

fn start(tool: &str) -> SketchBench {
    let mut bench = SketchBench::open();
    let command = format!("Sketch.{tool}");
    let started = bench
        .workspace
        .start_command_in_repl(&command, ToolLaunchMode::Create);
    started.unwrap_or_else(|cause| panic!("{tool}: {cause}"));
    bench
}

fn click(bench: &mut SketchBench, at: [f64; 2]) {
    let picked = bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
    assert_eq!(picked.error, "", "click at {at:?}");
}

fn type_sizes(bench: &mut SketchBench, sizes: &[(&str, &str)]) {
    for (id, raw) in sizes {
        let text = PanelValue::Expression((*raw).into());
        let edited = bench.workspace.edit_active_tool_field(id, text);
        assert_eq!(edited.error, "", "{id} {raw}");
    }
}

/// The kind and the size of each dimension, in millimeters or degrees.
fn dimensions(bench: &mut SketchBench) -> Vec<(String, i64)> {
    let listed = bench.ok(
        METHOD_SKETCH_DIMENSIONS,
        json!({"sketchIndex": bench.sketch}),
    );
    let rows = listed["dimensions"].as_array().cloned().unwrap_or_default();
    let read = |row: &Value| {
        let kind = row["kind"].as_str().expect("kind").to_owned();
        let value = row["value"].as_f64().expect("value");
        let shown = match kind.as_str() {
            "angle" => value.to_degrees(),
            _ => value * 10.0,
        };
        (kind, shown.round() as i64)
    };
    rows.iter().map(read).collect()
}

/// Draw with a typed length and angle, and then with a typed width.
fn draw(tool: &str) -> SketchBench {
    let mut bench = start(tool);
    click(&mut bench, ORIGIN);
    type_sizes(&mut bench, &[("primary", "60 mm"), ("angle", "30 deg")]);
    click(&mut bench, NEAR);
    type_sizes(&mut bench, &[("secondary", "40 mm")]);
    click(&mut bench, ABOVE);
    bench
}

fn solid_lengths(bench: &mut SketchBench) -> Vec<i64> {
    let lines = bench.of_kind("line").into_iter();
    let solid = lines.filter(|line| line["construction"] == false);
    let length = |line: Value| {
        let at = |end: usize, axis: usize| line["points"][end][axis].as_f64().expect("number");
        let length = (at(1, 0) - at(0, 0)).hypot(at(1, 1) - at(0, 1));
        (length * 10.0).round() as i64
    };
    solid.map(length).collect()
}

#[test]
fn an_oblique_rectangle_has_a_typed_length_angle_and_width() {
    for tool in ["Rectangle.ThreePoint", "Rectangle.ThreePointCenter"] {
        let mut bench = draw(tool);
        assert_eq!(solid_lengths(&mut bench), [60, 40, 60, 40], "{tool}");
        let mut found = dimensions(&mut bench);
        found.sort();
        let expected = [("angle", 30), ("distance", 40), ("distance", 60)];
        let expected = expected.map(|(kind, size)| (kind.to_owned(), size));
        assert_eq!(found, expected, "{tool}");
    }
}

#[test]
fn a_straight_slot_has_a_typed_length_angle_and_width() {
    for (tool, side) in [("Slot", 60), ("Slot.Overall", 20)] {
        let mut bench = draw(tool);
        assert_eq!(solid_lengths(&mut bench), [side, side], "{tool}");
        let kinds = dimensions(&mut bench);
        assert_eq!(kinds.len(), 3, "{tool}: {kinds:?}");
        assert!(kinds.contains(&("diameter".into(), 40)), "{kinds:?}");
        assert!(kinds.contains(&("angle".into(), 30)), "{kinds:?}");
    }
}

#[test]
fn each_step_shows_only_its_own_fields() {
    let mut bench = start("Rectangle.ThreePoint");
    click(&mut bench, ORIGIN);
    let sizes = |bench: &SketchBench| {
        let sizes = bench.workspace.sketch_sizes_at(NEAR, RADIUS_CM);
        let sizes = sizes.expect("sizes at the pointer");
        sizes.into_keys().collect::<Vec<_>>()
    };
    assert_eq!(sizes(&bench), ["angle", "primary"]);
    click(&mut bench, NEAR);
    assert_eq!(sizes(&bench), ["secondary"]);
}

#[test]
fn a_zero_size_is_refused_in_its_field() {
    let mut bench = start("Rectangle.ThreePointCenter");
    click(&mut bench, ORIGIN);
    let refusal = |bench: &SketchBench| match bench.workspace.check_sketch_pick(NEAR, RADIUS_CM) {
        SketchPickCheck::Refused { field, .. } => field,
        other => panic!("zero size: expected a refusal, got {other:?}"),
    };
    type_sizes(&mut bench, &[("primary", "0")]);
    assert_eq!(refusal(&bench), Some("primary"));
    type_sizes(&mut bench, &[("primary", "60 mm")]);
    click(&mut bench, NEAR);
    type_sizes(&mut bench, &[("secondary", "0")]);
    assert_eq!(refusal(&bench), Some("secondary"));
}

#[test]
fn a_rectangle_with_a_typed_zero_draws_nothing() {
    for tool in ["Rectangle", "Rectangle.Center"] {
        let mut bench = start(tool);
        click(&mut bench, ORIGIN);
        type_sizes(&mut bench, &[("primary", "0"), ("secondary", "4 mm")]);
        let check = bench.workspace.check_sketch_pick(NEAR, RADIUS_CM);
        assert!(matches!(check, SketchPickCheck::DrawsNothing), "{check:?}");
    }
}

#[test]
fn the_same_place_twice_is_no_rectangle() {
    for tool in ["Rectangle", "Rectangle.ThreePoint"] {
        let mut bench = start(tool);
        click(&mut bench, ORIGIN);
        let check = bench.workspace.check_sketch_pick(ORIGIN, RADIUS_CM);
        assert!(matches!(check, SketchPickCheck::Refused { .. }), "{tool}: {check:?}");
    }
}
