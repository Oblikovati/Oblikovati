// SPDX-License-Identifier: GPL-2.0-only

//! Selection of entities in the open sketch, and the commands that use it (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{
    SketchAnnotation, SketchOverlayPalette, SketchRenderPlane, ToolLaunchMode,
};
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;
const ON_FIRST: [f64; 2] = [2.0, 0.0];
const ON_SECOND: [f64; 2] = [2.0, 1.0];

/// Two lines, one of them not horizontal.
fn two_lines() -> (SketchBench, [u64; 2]) {
    let mut bench = SketchBench::open();
    let first = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    let second = bench.add("line", json!({"points": [[0.0, 0.9], [4.0, 1.1]]}));
    (bench, [first, second])
}

fn select(bench: &mut SketchBench, at: [f64; 2], extend: bool) -> Vec<u64> {
    bench
        .workspace
        .select_sketch_entity_at(at, RADIUS_CM, extend);
    bench.workspace.selected_sketch_entities()
}

fn start(bench: &mut SketchBench, command: &str) {
    bench
        .workspace
        .start_command_in_repl(command, ToolLaunchMode::Create)
        .expect("tool");
}

fn count(bench: &mut SketchBench, method: &str, list: &str) -> usize {
    let reply = bench.ok(method, json!({"sketchIndex": bench.sketch}));
    reply[list].as_array().map_or(0, Vec::len)
}

#[test]
fn a_click_selects_and_an_extending_click_adds_or_removes() {
    let (mut bench, [first, second]) = two_lines();
    assert_eq!(select(&mut bench, ON_FIRST, false), [first]);
    assert_eq!(select(&mut bench, ON_SECOND, true), [first, second]);
    assert_eq!(select(&mut bench, ON_FIRST, true), [second]);
    assert_eq!(select(&mut bench, [9.0, 9.0], true), [second]);
    let refs = bench.ok(METHOD_MODEL_SELECTION, json!({}))["refs"].clone();
    let expected = format!("sketch:{}/entity/{second}", bench.sketch_id());
    assert_eq!(refs, json!([expected]), "add-ins see the selection");
    assert!(select(&mut bench, [9.0, 9.0], false).is_empty());
}

#[test]
fn the_entities_at_one_place_come_with_the_points_first() {
    let (mut bench, [first, _]) = two_lines();
    let crossing = bench.add("line", json!({"points": [[0.0, 0.0], [0.0, 3.0]]}));
    let near = bench.workspace.sketch_entities_near([0.0; 2], RADIUS_CM);
    let kinds: Vec<&str> = near.iter().map(|(_, kind)| kind.0.as_ref()).collect();
    let lines = kinds.iter().skip_while(|kind| **kind == "point");
    assert_eq!(lines.collect::<Vec<_>>(), [&"line", &"line"], "{kinds:?}");
    assert_eq!(kinds[0], "point");
    let numbers: Vec<u64> = near.iter().map(|(id, _)| *id).collect();
    assert!(numbers.contains(&first) && numbers.contains(&crossing));
    assert!(bench.workspace.select_sketch_entity(crossing, false));
    assert_eq!(bench.workspace.selected_sketch_entities(), [crossing]);
    assert!(!bench.workspace.select_sketch_entity(9999, false));
    assert_eq!(bench.workspace.selected_sketch_entities(), [crossing]);
}

#[test]
fn the_end_that_two_lines_share_is_one_point() {
    let (mut bench, [first, _]) = two_lines();
    let second = bench.add("line", json!({"points": [[4.0, 0.0], [4.0, -3.0]]}));
    let near = bench.workspace.sketch_entities_near([4.0, 0.0], RADIUS_CM);
    let kinds: Vec<&str> = near.iter().map(|(_, kind)| kind.0.as_ref()).collect();
    assert_eq!(kinds, ["point", "line", "line"]);
    let selected = select(&mut bench, [4.0, 0.0], false);
    assert_eq!(selected, [near[0].0], "a click selects the point");
    assert!(![first, second].contains(&selected[0]));
    let deleted = bench.workspace.delete_sketch_selection();
    assert!(deleted.expect("the point has lines").iter().sum::<usize>() > 0);
}

#[test]
fn selected_entities_have_the_selection_colour() {
    let (mut bench, _) = two_lines();
    select(&mut bench, ON_FIRST, false);
    let strokes = bench
        .workspace
        .preview_sketch_click(None, SketchRenderPlane::XY, &[])
        .expect("an open sketch");
    let batch = strokes.sample(0.01, &SketchOverlayPalette::default());
    assert_eq!(batch.expect("samples").items.len(), 1);
}

#[test]
fn delete_removes_the_geometry_its_dimension_and_the_parameter_in_one_step() {
    let (mut bench, [first, _]) = two_lines();
    let before = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    let width = json!({"sketchIndex": bench.sketch, "kind": "distance", "entities": [first],
        "expression": "40 mm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, width);
    let with_width = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(with_width, before + 1);
    select(&mut bench, ON_FIRST, false);
    let deleted = bench.workspace.delete_sketch_selection();
    let [entities, constraints] = deleted.expect("deleted");
    assert!(entities >= 1 && constraints == 0);
    assert_eq!(bench.of_kind("line").len(), 1);
    assert_eq!(
        bench.of_kind("point").len(),
        1,
        "only the sketch origin stays"
    );
    let after = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(after, before);
    assert!(bench.workspace.selected_sketch_entities().is_empty());
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(bench.of_kind("line").len(), 2);
    let restored = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(restored, with_width);
}

/// Two lines; the first has a dimension of 40 mm and a horizontal relation.
fn constrained_lines() -> (SketchBench, [u64; 2]) {
    let (mut bench, [first, _]) = two_lines();
    let width = json!({"sketchIndex": bench.sketch, "kind": "distance", "entities": [first],
        "expression": "40 mm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, width);
    let level = json!({"sketchIndex": bench.sketch, "kind": "horizontal", "entities": [first]});
    bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, level);
    let mut marks = [0; 2];
    for row in bench.workspace.sketch_annotations().expect("marks") {
        match row {
            SketchAnnotation::Dimension(label) => marks[0] = label.constraint,
            SketchAnnotation::Relation {
                constraint,
                text: "H",
                ..
            } => marks[1] = constraint,
            _ => {}
        }
    }
    (bench, marks)
}

#[test]
fn a_dimension_and_a_relation_are_deleted_in_one_step_without_their_line() {
    let (mut bench, [dimension, level]) = constrained_lines();
    let counts = |bench: &mut SketchBench| {
        [
            count(bench, METHOD_PARAMETERS_LIST, "parameters"),
            count(bench, METHOD_SKETCH_CONSTRAINTS, "constraints"),
        ]
    };
    let before = counts(&mut bench);
    assert!(bench.workspace.select_sketch_constraint(dimension, false));
    assert!(bench.workspace.select_sketch_constraint(level, true));
    assert!(!bench.workspace.select_sketch_constraint(9999, true));
    let selected = bench.workspace.selected_sketch_constraints();
    assert_eq!(selected, [dimension, level]);
    assert!(bench.workspace.selected_sketch_entities().is_empty());
    let deleted = bench.workspace.delete_sketch_selection();
    assert_eq!(deleted.expect("deleted"), [0, 2]);
    assert_eq!(bench.of_kind("line").len(), 2);
    let after = counts(&mut bench);
    assert_eq!(after[0] + 1, before[0], "the parameter is gone");
    assert!(after[1] < before[1]);
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(counts(&mut bench), before);
}

#[test]
fn the_api_deletes_a_dimension_with_its_parameter_unless_an_expression_reads_it() {
    let (mut bench, _) = constrained_lines();
    let with_width = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    let request = json!({"sketchIndex": bench.sketch, "dimensionIndex": 0});
    bench.ok(METHOD_SKETCH_DELETE_DIMENSION, request.clone());
    let without = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(without + 1, with_width);

    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    let listed = bench.ok(METHOD_PARAMETERS_LIST, json!({}));
    let rows = listed["parameters"].as_array().expect("parameters");
    let name = rows.last().expect("width")["name"].as_str().expect("name");
    let reader = json!({"name": "twice", "expression": format!("{name} * 2")});
    bench.ok(METHOD_PARAMETERS_ADD, reader);
    let with_reader = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    bench.ok(METHOD_SKETCH_DELETE_DIMENSION, request);
    let kept = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(kept, with_reader, "an expression reads the parameter");
}

#[test]
fn a_dimension_label_moves_in_one_step_and_its_value_stays() {
    let (mut bench, [dimension, level]) = constrained_lines();
    let read = |bench: &mut SketchBench| {
        let rows = bench.workspace.sketch_annotations().expect("labels");
        rows.into_iter().find_map(|row| match row {
            SketchAnnotation::Dimension(label) => Some((label.at, label.text)),
            _ => None,
        })
    };
    let before = read(&mut bench);
    let moved = bench.workspace.move_sketch_dimension(dimension, [1.0, 7.0]);
    moved.expect("moved");
    assert_eq!(read(&mut bench), Some(([1.0, 7.0, 0.0], "40".into())));
    let refused = bench.workspace.move_sketch_dimension(level, [1.0, 7.0]);
    assert!(refused.is_err(), "a relation has no label");
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(read(&mut bench), before);
}

#[test]
fn delete_without_a_selection_is_refused() {
    let (mut bench, _) = two_lines();
    let refused = bench.workspace.delete_sketch_selection();
    let reason = refused.unwrap_err().to_string();
    assert!(reason.contains("expected selected entities"), "{reason}");
}

#[test]
fn a_constraint_uses_the_entities_that_are_selected_before_it_starts() {
    let (mut bench, _) = two_lines();
    select(&mut bench, ON_FIRST, false);
    select(&mut bench, ON_SECOND, true);
    let before = count(&mut bench, METHOD_SKETCH_CONSTRAINTS, "constraints");
    start(&mut bench, "Sketch.Parallel");
    let step = bench.workspace.pick_selection_with_sketch_tool();
    let step = step.expect("the constraint takes a selection");
    assert_eq!((step.error.as_str(), step.awaiting), ("", false));
    assert_eq!(
        count(&mut bench, METHOD_SKETCH_CONSTRAINTS, "constraints"),
        before + 1
    );
}

#[test]
fn trim_and_line_do_not_take_the_selection() {
    let (mut bench, [first, _]) = two_lines();
    select(&mut bench, ON_FIRST, false);
    for command in ["Sketch.Trim", "Sketch.Line"] {
        start(&mut bench, command);
        assert!(bench.workspace.pick_selection_with_sketch_tool().is_none());
        assert_eq!(bench.workspace.selected_sketch_entities(), [first]);
    }
}

#[test]
fn new_shapes_are_construction_geometry_while_the_format_is_on() {
    let mut bench = SketchBench::open();
    let modes = json!({"modes": {"construction": true, "centerline": false, "centerPoint": false}});
    bench.ok(METHOD_SKETCH_SET_FORMAT_MODES, modes);
    start(&mut bench, "Sketch.Circle");
    bench.workspace.apply_sketch_format_to_tool();
    for at in [[0.0, 0.0], [1.0, 0.0]] {
        bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
    }
    let circle: Value = bench.of_kind("circle")[0].clone();
    assert_eq!(circle["construction"], true, "{circle}");
}
