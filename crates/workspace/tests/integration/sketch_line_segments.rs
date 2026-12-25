// SPDX-License-Identifier: GPL-2.0-only
//! The Line command puts each segment into the open sketch at once (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::json;

const ASKS_START: &str = "Select start of line or enter coordinates";

fn line_count(bench: &mut SketchBench) -> usize {
    bench.of_kind("line").len()
}

#[test]
fn each_segment_is_in_the_sketch_before_the_command_ends() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 10,0");
    assert_eq!(line_count(&mut bench), 1);
    bench.type_line("10,5");
    assert_eq!(line_count(&mut bench), 2);
    bench.workspace.escape_command_line();
    assert_eq!(line_count(&mut bench), 2);
    for left in [1, 0] {
        bench.workspace.undo(bench.document).expect("undo");
        assert_eq!(line_count(&mut bench), left);
    }
}

#[test]
fn the_word_undo_removes_one_segment_and_the_command_continues_there() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 10,0 10,5");
    bench.type_line("UNDO");
    assert_eq!(line_count(&mut bench), 1);
    bench.type_line("UNDO");
    assert_eq!(line_count(&mut bench), 0);
    bench.type_line("0,20");
    let ends = bench.of_kind("line")[0]["points"].clone();
    assert_eq!(ends, json!([[0.0, 0.0], [0.0, 2.0]]));
}

#[test]
fn close_uses_the_first_corner_and_asks_for_a_new_chain() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 40,0 40,30");
    let closed = bench.workspace.submit_command_line("Close");
    assert_eq!(
        (closed.error.as_str(), closed.prompt.as_str()),
        ("", ASKS_START)
    );
    assert_eq!(line_count(&mut bench), 3);
    let regions = bench.ok(METHOD_SKETCH_PROFILES, json!({"sketchIndex": bench.sketch}));
    let area = regions["profiles"][0]["area"].as_f64().expect("area");
    assert!((area - 6.0).abs() < 1.0e-9, "{area}"); // tol:test
}

#[test]
fn close_after_one_segment_is_refused() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE 0,0 40,0");
    let refused = bench.workspace.submit_command_line("Close").error;
    assert!(refused.contains("at least 2 segments"), "{refused}");
    assert_eq!(line_count(&mut bench), 1);
}
