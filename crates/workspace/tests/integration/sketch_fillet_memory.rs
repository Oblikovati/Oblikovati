// SPDX-License-Identifier: GPL-2.0-only
//! The fillet tool keeps its radius and its group of equal arcs for each document (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{METHOD_SKETCH_CONSTRAINTS, METHOD_SKETCH_CREATE, METHOD_SKETCH_EDIT};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DocumentKind;
use serde_json::json;

/// Draw a square; returns its lines.
fn square(bench: &mut SketchBench) -> Vec<u64> {
    bench.add("rectangle", json!({"points": [[0, 0], [4, 4]]}));
    let lines = bench.of_kind("line").into_iter();
    lines.map(|line| line["id"].as_u64().expect("id")).collect()
}

fn open_second_document(bench: &mut SketchBench) {
    let kind = DocumentKind::Part;
    let made = bench
        .workspace
        .create_document(kind, "Other", "0.1.0", &mut bench.guids);
    made.expect("a second part");
    bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": 0}));
}

fn equal_arcs(bench: &mut SketchBench) -> usize {
    let listed = bench.ok(METHOD_SKETCH_CONSTRAINTS, json!({"sketchIndex": 0}));
    listed.to_string().to_lowercase().matches("equal").count()
}

fn start_fillet(bench: &mut SketchBench) {
    let started = bench
        .workspace
        .start_command_in_repl("Sketch.Fillet", ToolLaunchMode::Create);
    started.expect("the fillet tool");
}

/// The radius that the open fillet tool shows.
fn offered_radius(bench: &SketchBench) -> String {
    let tool = bench.workspace.repl().active_tool().expect("the tool");
    format!("{:?}", tool.commit_values()["primary"])
}

fn fillet(bench: &mut SketchBench, sides: [u64; 2], radius: &str) {
    start_fillet(bench);
    let picks = PanelValue::Selection(sides.map(|id| id.to_string()).to_vec());
    let radius = PanelValue::Expression(radius.into());
    for (field, value) in [("entities", picks), ("primary", radius)] {
        bench.workspace.edit_active_tool_field(field, value);
    }
    bench.workspace.commit_active_tool(false).expect("a fillet");
}

/// The first part makes an arc of 3 mm. The arc with the same number in the second part has 5 mm,
/// and a process-wide memory made it equal to the next arc of the second part.
#[test]
fn a_document_does_not_use_the_fillet_of_another_document() {
    let mut bench = SketchBench::open();
    let first = bench.document;
    let sides = square(&mut bench);
    open_second_document(&mut bench);
    let second = bench.workspace.active_document_id().expect("active");
    assert_eq!(square(&mut bench), sides);
    fillet(&mut bench, [sides[0], sides[1]], "5 mm");
    let number = bench.of_kind("arc")[0]["id"].clone();
    let go_to = |bench: &mut SketchBench, id| bench.workspace.set_active_document(id);
    go_to(&mut bench, first).expect("the first part");
    start_fillet(&mut bench);
    assert!(offered_radius(&bench).contains("2 mm"));
    fillet(&mut bench, [sides[0], sides[1]], "3 mm");
    assert_eq!(bench.of_kind("arc")[0]["id"], number);
    go_to(&mut bench, second).expect("the second part");
    fillet(&mut bench, [sides[1], sides[2]], "3 mm");
    assert_eq!(equal_arcs(&mut bench), 0);
    go_to(&mut bench, first).expect("the first part");
    start_fillet(&mut bench);
    assert!(offered_radius(&bench).contains("3.000 mm"));
}

#[test]
fn arcs_are_equal_until_the_tool_closes() {
    let mut bench = SketchBench::open();
    let sides = square(&mut bench);
    fillet(&mut bench, [sides[0], sides[1]], "3 mm");
    fillet(&mut bench, [sides[1], sides[2]], "3 mm");
    let equal = equal_arcs(&mut bench);
    assert!(equal > 0);
    bench.type_line("FILLET");
    assert!(offered_radius(&bench).contains("3.000 mm"));
    let _ = bench.workspace.escape_command_line();
    fillet(&mut bench, [sides[2], sides[3]], "3 mm");
    assert_eq!(equal_arcs(&mut bench), equal);
}

/// The switch and the radius come back when the tool starts again (fillet-14).
#[test]
fn independent_fillets_stay_independent() {
    let mut bench = SketchBench::open();
    let sides = square(&mut bench);
    start_fillet(&mut bench);
    let picks = PanelValue::Selection(vec![sides[0].to_string(), sides[1].to_string()]);
    let radius = PanelValue::Expression("0.5 mm".into());
    let switch = PanelValue::Toggle(true);
    for (field, value) in [("equal", switch), ("entities", picks), ("primary", radius)] {
        bench.workspace.edit_active_tool_field(field, value);
    }
    bench.workspace.commit_active_tool(false).expect("a fillet");
    start_fillet(&mut bench);
    assert!(offered_radius(&bench).contains("0.500 mm"));
    let tool = bench.workspace.repl().active_tool().expect("the tool");
    let switch = tool.commit_values().get("equal").cloned();
    assert_eq!(switch, Some(PanelValue::Text("on".into())));
}
