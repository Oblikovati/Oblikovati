// SPDX-License-Identifier: GPL-2.0-only
//! A text on a curve of the open sketch: one undo step, and its curve (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::{types::SketchTextStyle, wire::METHOD_TRANSACTION_UNDO};
use oblikovati_workspace::PathTextLayout;
use serde_json::json;

fn letters(content: &str) -> SketchTextStyle {
    SketchTextStyle {
        content: content.into(),
        height: 0.35,
        ..Default::default()
    }
}

#[test]
fn a_text_on_a_line_keeps_its_layout_and_leaves_with_one_undo() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    let layout = PathTextLayout {
        second_direction: true,
        second_position: true,
        fits_text: true,
        offset: 0.2,
        stretch_percent: 150.0,
        ..PathTextLayout::on(line)
    };
    let text = bench
        .workspace
        .write_path_text(None, letters("ab"), &layout);
    let text = text.expect("the text");
    assert_eq!(bench.workspace.text_path_layout(text), Some(layout));
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(bench.workspace.text_path_layout(text), None);
}

#[test]
fn only_a_line_or_an_arc_is_a_curve_for_a_text() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    let circle = json!({"points": [[0.0, 5.0]], "radius": "1 cm"});
    let circle = bench.add("circle", circle);
    let near = |at| bench.workspace.text_path_near(at, 0.1);
    assert_eq!(near([1.0, 0.05]), Some(line));
    assert_eq!(near([1.0, 5.0]), None);
    assert!(!bench.workspace.text_path_is_arc(line));
    let on_circle = PathTextLayout::on(circle);
    let refused = bench
        .workspace
        .write_path_text(None, letters("ab"), &on_circle);
    assert!(refused.is_err());
}
