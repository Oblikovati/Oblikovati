// SPDX-License-Identifier: GPL-2.0-only
//! A click on a point of a visible 3D sketch that is not open (#4429).

use super::{
    call_wire,
    model_selection_tests::click_model,
    part_panel_picks_tests::{frame, runtime_over_box},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::METHOD_SKETCH3_D_ADD_ENTITY;
use serde_json::json;

const END: [f64; 3] = [4.0, -1.0, 0.0];

/// A closed 3D sketch with one line beside the box.
fn runtime_with_a_line() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [END, [4.0, 2.0, 0.0]]});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
    rt.start_command("Sketch3D.Finish")
        .expect("finish the sketch");
    frame(&mut rt);
    assert!(rt.open_spatial_sketch().is_none());
    rt
}

#[test]
fn the_end_of_a_line_is_a_point_with_a_cue_and_a_toolbar() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    let at = rt.view_pixel(END).expect("pixel");
    click_model(&mut rt, at, false);
    frame(&mut rt);
    let shown = rt.build_frame_commands();
    let cue = shown.sketch_pick_cue.expect("a cue");
    assert_eq!(
        cue.candidates,
        ["1. Point (3D Sketch1)", "2. Curve (3D Sketch1)"]
    );
    assert_eq!(shown.sketch_item_place.expect("a place").pixel, at);
}

#[test]
fn a_curve_of_a_closed_sketch_is_selected_and_has_an_outline() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    let at = rt.view_pixel([4.0, 0.5, 0.0]).expect("pixel");
    click_model(&mut rt, at, false);
    frame(&mut rt);
    let shown = rt.build_frame_commands();
    let cue = shown.sketch_pick_cue.expect("a cue");
    assert_eq!(cue.candidates, ["1. Curve (3D Sketch1)"]);
    assert!(rt.selected_model_items()[0].starts_with("entity:"));
    assert!(!rt.status_message().contains("cannot be shown"));
}

#[test]
fn a_click_on_nothing_takes_the_cue_and_the_toolbar_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    let at = rt.view_pixel(END).expect("pixel");
    click_model(&mut rt, at, false);
    let beside = rt.view_pixel([6.0, 5.0, 0.0]).expect("pixel");
    click_model(&mut rt, beside, false);
    frame(&mut rt);
    let shown = rt.build_frame_commands();
    assert!(rt.selected_model_items().is_empty());
    assert!(shown.sketch_pick_cue.is_none() && shown.sketch_item_place.is_none());
}
