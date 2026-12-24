// SPDX-License-Identifier: GPL-2.0-only
//! The commands that format, measure, and check a sketch, and that change its frame (#4395).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::{Value, json};

/// Start the command, fill its fields, and press OK.
fn run(bench: &mut SketchBench, command: &str, fields: &[(&str, &str)]) -> Result<String, String> {
    bench
        .workspace
        .start_command_in_repl(command, ToolLaunchMode::Create)
        .map_err(|cause| cause.to_string())?;
    for (field, value) in fields {
        let value = PanelValue::Text((*value).into());
        let edited = bench.workspace.edit_active_tool_field(field, value);
        if !edited.error.is_empty() {
            return Err(edited.error);
        }
    }
    let done = bench.workspace.commit_active_tool(false);
    done.map_err(|cause| cause.to_string())
}

fn square(bench: &mut SketchBench) {
    bench.type_line("RECTANG 0,0 20,10");
}

fn format_of(bench: &mut SketchBench, entity: u64) -> Value {
    bench.ok(METHOD_SKETCH_GET_ENTITY_FORMAT, json!({"entityId": entity}))["format"].clone()
}

#[test]
fn format_changes_only_the_given_values_of_the_selected_curves() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [1.0, 0.0]]}));
    let other = bench.add("line", json!({"points": [[0.0, 1.0], [1.0, 1.0]]}));
    for fields in [
        [("lineType", "Dashed"), ("weight", "0.5 mm")],
        [("lineType", "Keep"), ("color", "#FF8000")],
    ] {
        bench
            .workspace
            .select_sketch_entity_at([0.5, 0.0], 0.05, false);
        bench
            .workspace
            .start_command_in_repl("Sketch.Format", ToolLaunchMode::Create)
            .expect("format");
        bench.workspace.pick_selection_with_sketch_tool();
        for (field, value) in fields {
            let value = PanelValue::Text(value.into());
            bench.workspace.edit_active_tool_field(field, value);
        }
        bench.workspace.commit_active_tool(false).expect("format");
    }
    let format = format_of(&mut bench, line);
    assert_eq!(format["lineType"], "dashed", "{format}");
    assert_eq!(format["lineWeight"], 0.5, "{format}");
    let color = &format["overrideColor"];
    assert_eq!([&color["r"], &color["g"], &color["b"]], [255, 128, 0]);
    let inherited = format_of(&mut bench, other);
    assert!(inherited.get("lineType").is_none(), "{inherited}");
}

#[test]
fn format_refuses_a_wrong_color_and_an_unknown_line_type() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [1.0, 0.0]]}));
    bench.type_line("SKETCHFORMAT");
    let entities = PanelValue::Selection(vec![line.to_string()]);
    bench.workspace.edit_active_tool_field("entities", entities);
    let unknown = PanelValue::Choice("Wavy".into());
    let refused = bench.workspace.edit_active_tool_field("lineType", unknown);
    assert!(refused.error.contains("Phantom"), "{}", refused.error);
    let color = PanelValue::Text("red".into());
    bench.workspace.edit_active_tool_field("color", color);
    let refused = bench.workspace.commit_active_tool(false).unwrap_err();
    assert!(refused.to_string().contains("RRGGBB"), "{refused}");
}

#[test]
fn region_properties_report_in_document_units_without_an_undo_step() {
    let mut bench = SketchBench::open();
    square(&mut bench);
    let report = run(&mut bench, "Sketch.RegionProperties", &[]).expect("a report");
    assert!(
        report.contains("area 200 mm^2, perimeter 60 mm"),
        "{report}"
    );
    assert!(report.contains("centroid (10, 5) mm"), "{report}");
    let refused = run(&mut bench, "Sketch.RegionProperties", &[("profile", "4")]).unwrap_err();
    assert!(refused.contains("0..1 closed profiles"), "{refused}");
    bench.workspace.undo(bench.document).expect("undo");
    assert!(bench.of_kind("line").is_empty(), "the report made no step");
}

#[test]
fn the_command_window_shows_the_report_of_the_doctor() {
    let mut bench = SketchBench::open();
    bench.type_line("SKETCHDOCTOR");
    let reply = bench.workspace.submit_command_line("");
    let shown = reply.output.unwrap_or_default().join("\n");
    assert!(shown.contains("no problems found"), "{shown}");
}

#[test]
fn the_doctor_selects_the_curves_that_have_a_problem() {
    let mut bench = SketchBench::open();
    square(&mut bench);
    let open = bench.add("line", json!({"points": [[5.0, 0.0], [6.0, 0.0]]}));
    let report = run(&mut bench, "Sketch.Doctor", &[("check", "Open loops")]).expect("a report");
    assert_eq!(
        report,
        format!("Sketch Doctor: 1 problem. Open loop: {open}")
    );
    assert_eq!(bench.workspace.selected_sketch_entities(), [open]);
}

#[test]
fn the_coordinate_system_of_a_finished_sketch_changes_as_one_undo_step() {
    let mut bench = SketchBench::new();
    let sketch = bench.sketch_id().to_string();
    let fields = [
        ("sketch", sketch.as_str()),
        ("origin", "10 mm, 20 mm, 0"),
        ("axis", "origin/axis/y"),
    ];
    run(&mut bench, "Sketch.EditCoordinateSystem", &fields).expect("a new frame");
    let body = json!({"sketchIndex": bench.sketch});
    let frame = bench.ok(METHOD_SKETCH_GET_COORDINATE_FRAME, body.clone());
    assert_eq!(frame["origin"], json!([1.0, 2.0, 0.0]), "{frame}");
    let turned = frame["xAxis"][1].as_f64().expect("a direction");
    assert!((turned - 1.0).abs() < 1e-12, "{frame}");
    bench.workspace.undo(bench.document).expect("undo");
    let frame = bench.ok(METHOD_SKETCH_GET_COORDINATE_FRAME, body);
    assert_eq!(frame["origin"], json!([0.0, 0.0, 0.0]), "{frame}");
}

#[test]
fn the_coordinate_system_command_names_what_it_needs() {
    let mut bench = SketchBench::new();
    let refused = run(&mut bench, "Sketch.EditCoordinateSystem", &[]).unwrap_err();
    assert!(refused.contains("the number of a sketch"), "{refused}");
    let sketch = bench.sketch_id().to_string();
    let fields = [("sketch", sketch.as_str())];
    let refused = run(&mut bench, "Sketch.EditCoordinateSystem", &fields).unwrap_err();
    assert!(refused.contains("an origin or an axis"), "{refused}");
    bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": bench.sketch}));
    let refused = run(&mut bench, "Sketch.EditCoordinateSystem", &fields).unwrap_err();
    assert!(refused.contains("finish sketch"), "{refused}");
}
