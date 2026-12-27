// SPDX-License-Identifier: GPL-2.0-only
//! A tool that aims with its second pick asks for one step at a time: length and angle, and then
//! the width (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::SketchPickCheck;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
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
        assert!(
            matches!(check, SketchPickCheck::Refused { .. }),
            "{tool}: {check:?}"
        );
    }
}

/// The free directions of the sketch.
fn free_directions(bench: &mut SketchBench) -> i64 {
    let status = bench.ok(
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": bench.sketch}),
    );
    status["dof"].as_i64().expect("dof")
}

/// A slot has five free sizes: its place, its direction, its length, and its width.
#[test]
fn a_slot_with_typed_sizes_needs_only_its_place() {
    let mut empty = SketchBench::open();
    let before = free_directions(&mut empty);
    let mut clicked = start("Slot");
    for at in [[1.0, 1.0], [3.0, 1.7], [2.0, 2.4]] {
        click(&mut clicked, at);
    }
    let by_mouse = free_directions(&mut clicked) - before;
    let typed = free_directions(&mut draw("Slot")) - before;
    assert_eq!((before, by_mouse, typed), (0, 5, 0));
}

/// The status bar shows the count from the list of the sketches; it is the count of the solver.
#[test]
fn the_list_of_the_sketches_does_not_count_the_origin_as_free() {
    let mut bench = draw("Slot");
    let listed = bench.ok(METHOD_SKETCH_LIST, json!({}));
    assert_eq!(listed["sketches"][0]["dof"], json!(0), "{listed}");
}

#[test]
fn a_slot_with_one_place_for_both_centers_still_asks_for_its_width() {
    let mut bench = start("Slot");
    click(&mut bench, NEAR);
    let same = bench.workspace.check_sketch_pick(NEAR, RADIUS_CM);
    assert!(matches!(same, SketchPickCheck::Fits), "{same:?}");
    click(&mut bench, NEAR);
    type_sizes(&mut bench, &[("secondary", "0")]);
    let zero = bench.workspace.check_sketch_pick(ABOVE, RADIUS_CM);
    assert!(
        matches!(
            zero,
            SketchPickCheck::Refused {
                field: Some("secondary"),
                ..
            }
        ),
        "{zero:?}"
    );
}

/// The two caps of a slot are at the ends of the greatest distance.
#[test]
fn two_caps_report_the_full_length_of_the_slot() {
    let mut bench = draw("Slot");
    let caps: Vec<u64> = bench
        .of_kind("arc")
        .iter()
        .filter_map(|arc| arc["id"].as_u64())
        .collect();
    assert_eq!(caps.len(), 2);
    for cap in caps {
        bench.workspace.select_sketch_entity(cap, true);
    }
    // Measure takes the present selection.
    bench.workspace.start_sketch_measure().expect("measure");
    let rows = bench.workspace.sketch_measure_report().expect("report");
    assert!(
        rows.iter().any(|row| row == "Maximum Distance 100.000 mm"),
        "{rows:?}"
    );
}

/// The place of the third pick gives the side, and the short or the long way.
#[test]
fn an_arc_with_a_typed_radius_follows_the_side_of_the_pointer() {
    for (picked, depth) in [([0.4, 0.2], -1), ([0.4, -0.2], 1), ([0.4, 0.9], 1)] {
        let mut bench = start("Arc");
        click(&mut bench, ORIGIN);
        click(&mut bench, [0.8, 0.0]);
        type_sizes(&mut bench, &[("secondary", "5 mm")]);
        click(&mut bench, picked);
        let arcs = bench.of_kind("arc");
        let center = arcs[0]["points"][0][1].as_f64().expect("number");
        // Half a chord of 4 mm and a radius of 5 mm have the center 3 mm away.
        assert_eq!((center * 10.0).round() as i64, 3 * depth, "{picked:?}");
        assert_eq!(dimensions(&mut bench), [("radius".to_owned(), 5)]);
    }
}

#[test]
fn an_arc_refuses_a_radius_below_half_of_its_chord() {
    let mut bench = start("Arc");
    click(&mut bench, ORIGIN);
    click(&mut bench, [0.8, 0.0]);
    let check = |bench: &mut SketchBench, radius, at| {
        type_sizes(bench, &[("secondary", radius)]);
        bench.workspace.check_sketch_pick(at, RADIUS_CM)
    };
    let small = check(&mut bench, "3 mm", [0.4, 0.2]);
    let field = matches!(
        small,
        SketchPickCheck::Refused {
            field: Some("secondary"),
            ..
        }
    );
    assert!(field, "{small:?}");
    assert_eq!(check(&mut bench, "5 mm", [0.4, 0.2]), SketchPickCheck::Fits);
    let between = check(&mut bench, "5 mm", [0.4, 0.0]);
    assert_eq!(between, SketchPickCheck::StepsBack);
}
