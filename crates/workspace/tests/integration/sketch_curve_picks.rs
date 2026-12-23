// SPDX-License-Identifier: GPL-2.0-only
//! A shape that the user starts or ends on a curve stays on this curve, and the tool tells the
//! user what the next pick is (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::ToolLaunchMode;
use serde_json::json;

const RADIUS_CM: f64 = 0.1;

fn start(bench: &mut SketchBench, tool: &str) {
    let command = format!("Sketch.{tool}");
    let started = bench
        .workspace
        .start_command_in_repl(&command, ToolLaunchMode::Create);
    started.expect("tool");
}

fn pick(bench: &mut SketchBench, at: [f64; 2]) -> String {
    let step = bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
    assert_eq!(step.error, "", "{at:?}");
    step.prompt
}

fn draw(bench: &mut SketchBench, tool: &str, clicks: &[[f64; 2]]) {
    start(bench, tool);
    for &at in clicks {
        pick(bench, at);
    }
    if tool == "Line" {
        assert_eq!(bench.workspace.escape_command_line().error, "");
    }
}

fn relations(bench: &mut SketchBench) -> Vec<String> {
    let body = json!({"sketchIndex": bench.sketch});
    let reply = bench.ok(METHOD_SKETCH_CONSTRAINTS, body);
    let rows = reply["constraints"].as_array().expect("constraints").iter();
    let kinds = rows.map(|row| row["kind"].as_str().expect("kind").to_owned());
    kinds.filter(|kind| kind != "ground").collect()
}

/// A line from (0, 1) to (4, 3), which has no direction relation.
fn sloped_line() -> SketchBench {
    let mut bench = SketchBench::open();
    draw(&mut bench, "Line", &[[0.0, 1.0], [4.0, 3.0]]);
    assert!(relations(&mut bench).is_empty());
    bench
}

#[test]
fn a_line_that_starts_on_a_line_stays_on_it() {
    let mut bench = sloped_line();
    draw(&mut bench, "Line", &[[2.0, 2.0], [3.0, 6.0]]);
    assert_eq!(relations(&mut bench), ["pointOnLine"]);
}

#[test]
fn a_point_and_a_circle_center_can_be_on_a_curve() {
    let mut bench = SketchBench::open();
    draw(&mut bench, "Circle", &[[0.0, 0.0], [2.0, 0.0]]);
    let before = relations(&mut bench);
    let on_circle = std::f64::consts::SQRT_2;
    draw(&mut bench, "Point", &[[on_circle, on_circle]]);
    let mut after = relations(&mut bench);
    assert_eq!(after.pop().as_deref(), Some("pointOnCircle"));
    assert_eq!(after, before);

    let mut bench = sloped_line();
    draw(&mut bench, "Circle", &[[2.0, 2.0], [2.0, 5.0]]);
    assert_eq!(relations(&mut bench), ["pointOnLine"]);
}

#[test]
fn a_line_along_the_picked_line_gets_no_relation_that_repeats() {
    let mut bench = sloped_line();
    draw(&mut bench, "Line", &[[1.0, 1.5], [3.0, 2.5]]);
    let kinds = relations(&mut bench);
    assert_eq!(kinds, ["pointOnLine", "pointOnLine"]);
    let info = bench.ok(METHOD_SKETCH_LIST, json!({}));
    assert_eq!(info["sketches"][0]["dof"], 6, "{info}");
}

#[test]
fn the_document_settings_switch_the_relation_off() {
    for setting in ["inferConstraints", "persistInferredConstraints"] {
        let mut bench = sloped_line();
        bench.change_settings(json!({setting: false}));
        draw(&mut bench, "Line", &[[2.0, 2.0], [3.0, 6.0]]);
        assert!(relations(&mut bench).is_empty(), "{setting}");
    }
}

#[test]
fn the_prompt_names_the_next_pick() {
    let mut bench = SketchBench::open();
    start(&mut bench, "Line");
    assert_eq!(pick(&mut bench, [0.0, 0.0]), "Specify the end of the line");
    let next = pick(&mut bench, [4.0, 2.0]);
    assert!(next.contains("press Enter to finish"), "{next}");
    let undone = bench.workspace.submit_command_line("UNDO");
    assert_eq!(undone.prompt, "Specify the end of the line");
    bench.workspace.escape_command_line();

    start(&mut bench, "Arc");
    assert_eq!(pick(&mut bench, [0.0, 5.0]), "Specify the end of the arc");
    assert_eq!(pick(&mut bench, [4.0, 5.0]), "Specify a point on the arc");
}
