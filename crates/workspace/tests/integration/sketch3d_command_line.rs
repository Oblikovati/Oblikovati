// SPDX-License-Identifier: GPL-2.0-only
//! A 3D sketch command reports success only when its entity is in the sketch (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::json;

fn entities(bench: &mut SketchBench) -> Vec<String> {
    let reply = bench.ok(METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let rows = reply["entities"].as_array().expect("entities").iter();
    rows.map(|row| row["kind"].as_str().expect("kind").to_owned())
        .collect()
}

#[test]
fn each_drawing_command_puts_its_entity_in_the_sketch() {
    let commands = [
        ("POINT3D 9,9,9", "point"),
        ("LINE3D 0,0,0 1,2,3", "line"),
        ("CIRCLE3D 0,0,0 2", "circle"),
        ("ARC3D 0,0,0 2,0,0 0,2,0", "arc"),
        ("SPLINE3D 0,0,0 1,1,1 2,0,2", "spline"),
        ("CVSPLINE3D 0,0,0 1,1,1 2,0,2 3,1,0", "controlPointSpline"),
    ];
    let mut bench = SketchBench::open();
    for (line, kind) in commands {
        let mut done = bench.workspace.submit_command_line(line);
        if bench.workspace.repl().active_tool().is_some() {
            done = bench.workspace.submit_command_line("");
        }
        assert_eq!(done.error, "", "{line}");
        let kinds = entities(&mut bench);
        // The list also holds the defining points of each curve, thus a point is not unique.
        let added = kinds.iter().filter(|item| *item == kind).count();
        assert_eq!(added, 1, "{line}: {kinds:?}");
    }
}

#[test]
fn a_refused_command_adds_nothing_and_shows_no_success() {
    let mut bench = SketchBench::open();
    let before = bench.workspace.submit_command_line("POINT3D 9,9,9");
    assert_eq!(before.error, "");
    // An arc whose end is not at the radius of its start.
    let mut refused = bench
        .workspace
        .submit_command_line("ARC3D 0,0,0 2,0,0 0,0,0");
    if refused.error.is_empty() {
        refused = bench.workspace.submit_command_line("");
    }
    assert_ne!(refused.error, "");
    let shown = format!("{:?}", refused.output);
    assert!(!shown.contains("Committed"), "{shown}");
    assert_eq!(entities(&mut bench), ["point"]);
}
