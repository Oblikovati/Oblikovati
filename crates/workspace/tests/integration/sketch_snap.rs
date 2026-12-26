// SPDX-License-Identifier: GPL-2.0-only

//! Snap options of the sketch tools, and the sketch settings that the document keeps (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;

fn set_options(bench: &mut SketchBench, change: Value) -> Result<Value, String> {
    let mut view = bench.ok(
        METHOD_OPTIONS_GET_GROUP,
        json!({"group": OPTION_GROUP_SKETCH}),
    );
    for (key, value) in change.as_object().expect("options") {
        view["sketch"][key] = value.clone();
    }
    bench.call(METHOD_OPTIONS_SET_GROUP, view)
}

fn draw_line(bench: &mut SketchBench, ends: [[f64; 2]; 2]) -> Value {
    bench
        .workspace
        .start_command_in_repl("Sketch.Line", ToolLaunchMode::Create)
        .expect("tool");
    for at in ends {
        bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
    }
    assert_eq!(bench.workspace.escape_command_line().error, "");
    bench.of_kind("line").last().expect("line")["points"].clone()
}

#[test]
fn free_clicks_go_to_the_snap_spacing_of_the_document() {
    let mut bench = SketchBench::open();
    let mut settings = bench.ok(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, json!({}));
    settings["settings"]["xSnapSpacing"] = json!(0.5);
    settings["settings"]["ySnapSpacing"] = json!(0.0);
    bench.ok(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, settings);
    let points = draw_line(&mut bench, [[1.2, 1.23], [2.8, 4.56]]);
    assert_eq!(points, json!([[1.0, 1.23], [3.0, 4.56]]), "zero is no snap");
    set_options(&mut bench, json!({"snapToGrid": false})).expect("options");
    let free = draw_line(&mut bench, [[5.2, 1.23], [6.8, 4.56]]);
    assert_eq!(free, json!([[5.2, 1.23], [6.8, 4.56]]));
}

#[test]
fn point_snap_can_be_off_for_drawing_tools() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    set_options(
        &mut bench,
        json!({"snapToPoints": false, "snapToGrid": false}),
    )
    .expect("options");
    let points = draw_line(&mut bench, [[4.05, 0.05], [4.0, 6.0]]);
    assert_eq!(points[0], json!([4.05, 0.05]));
    let near = bench.workspace.sketch_entity_near([2.0, 0.05], RADIUS_CM);
    assert!(near.is_some(), "a selection still finds the line");
}

#[test]
fn a_grid_without_a_positive_spacing_is_refused() {
    let mut bench = SketchBench::open();
    let refused = set_options(&mut bench, json!({"gridSpacingCm": 0.0})).unwrap_err();
    assert!(refused.contains("positive finite"), "{refused}");
    assert_eq!(bench.workspace.sketch_options().grid_spacing_cm, 1.0);
}

#[test]
fn sketch_settings_are_saved_and_undone_with_the_document() {
    let mut bench = SketchBench::open();
    let mut settings = bench.ok(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, json!({}));
    settings["settings"]["xSnapSpacing"] = json!(0.25);
    bench.ok(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, settings.clone());
    let path = "/snap.opd";
    bench.ok(
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"document": 1, "newFullDocumentName": path}),
    );
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    let undone = bench.ok(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, json!({}));
    assert_eq!(undone["settings"]["xSnapSpacing"], 0.1);
    bench.ok(METHOD_DOCUMENTS_CLOSE, json!({"id": 1, "force": true}));
    bench.ok(
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": path, "visible": true}),
    );
    let opened = bench.ok(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, json!({}));
    assert_eq!(opened, settings);
}

/// The tools took the position on the curve beside the end, thus the new line did not join it.
#[test]
fn a_line_starts_exactly_at_the_end_of_another_line() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[0.0, 0.0], [4.03, 1.0]]}));
    let points = draw_line(&mut bench, [[4.0, 0.98], [6.0, 6.0]]);
    assert_eq!(points[0], json!([4.03, 1.0]));
}

#[test]
fn a_tool_that_holds_points_takes_the_end_and_a_tool_that_cuts_takes_the_curve() {
    let mut bench = SketchBench::open();
    let ends = json!({"points": [[0.0, 0.0], [4.0, 1.0]]});
    let (line, points) = bench.add_with_points("line", ends);
    let mut picked = |command: &str| {
        let started = bench
            .workspace
            .start_command_in_repl(command, ToolLaunchMode::Create);
        started.expect("tool");
        bench
            .workspace
            .pick_with_sketch_tool([3.98, 0.99], RADIUS_CM);
        let tool = bench.workspace.repl().active_tool().expect("tool waits");
        match &tool.commit_values()["entities"] {
            PanelValue::Selection(ids) => ids.clone(),
            other => panic!("{command}: expected a selection, got {other:?}"),
        }
    };
    assert_eq!(picked("Sketch.Dimension"), [points[1].to_string()]);
    assert_eq!(picked("Sketch.Tangent"), [line.to_string()]);
}
