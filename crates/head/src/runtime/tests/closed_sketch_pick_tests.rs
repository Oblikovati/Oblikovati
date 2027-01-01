// SPDX-License-Identifier: GPL-2.0-only
//! A click on a point of a visible 3D sketch that is not open (#4429).

use super::{
    call_wire,
    model_selection_tests::click_model,
    part_panel_picks_tests::{frame, runtime_over_box},
    sketch_tool_input_tests::{Runtime, click, open_sketch},
};
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_EDIT, METHOD_SKETCH3_D_ADD_ENTITY,
    METHOD_SKETCH3_D_CREATE,
};
use oblikovati_gui::{GuiPickCueChoice, GuiShellAction};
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

/// `sketch/viewport-entity-interaction`: the end of a 3D line is at a point of the open 2D sketch.
#[test]
fn a_click_in_the_open_sketch_offers_the_curve_of_a_visible_3d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let spatial = call_wire(&mut rt, METHOD_SKETCH3_D_CREATE, json!({}));
    let line = json!({"sketchIndex": spatial["sketchIndex"], "kind": "line",
        "points": [[1.0, 1.0, 0.0], [1.0, 1.0, 3.0]]});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[1.0, 1.0], [3.0, 2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    call_wire(&mut rt, METHOD_SKETCH_EDIT, json!({"sketchIndex": 0}));
    frame(&mut rt);
    click(&mut rt, [1.0, 1.0]);
    frame(&mut rt);
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("a cue");
    assert_eq!(cue.active, 0);
    assert_eq!(
        cue.candidates,
        [
            "1. Point (Sketch1)",
            "2. Curve (Sketch1)",
            "3. Curve (3D Sketch1)"
        ]
    );
    rt.handle_shell_action(&GuiShellAction::SketchPickCue(GuiPickCueChoice::Choose(2)));
    frame(&mut rt);
    let cue = rt.build_frame_commands().sketch_pick_cue.expect("a cue");
    assert_eq!(cue.active, 2);
    assert!(rt.selected_model_items()[0].starts_with("entity:"));
    assert!(!rt.has_sketch_selection());
    click(&mut rt, [1.0, 1.0]);
    frame(&mut rt);
    assert!(rt.has_sketch_selection());
    assert_eq!(rt.selected_model_items(), Vec::<String>::new());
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

/// Scenario "Commit Y-axis alignment and measure a tracked curve" (#4405): Measure on the model took
/// only faces and edges.
#[test]
fn measure_on_the_model_takes_the_curves_of_finished_sketches() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_line();
    rt.start_command("Inspect.Measure").expect("measure");
    let at = rt.view_pixel([4.0, 0.5, 0.0]).expect("pixel");
    click_model(&mut rt, at, false);
    let rows = rt.build_frame_commands().measure_panel.expect("panel").rows;
    assert_eq!(rows, ["Selection 1: Curve", "Length 30.000 mm"]);
    assert_eq!(rt.status_message, "Length 30.000 mm");
}

#[test]
fn measure_on_the_model_gives_the_center_of_a_planar_circle() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let circle =
        json!({"sketchIndex": 0, "kind": "circle", "points": [[1.0, 2.0]], "radius": "3 mm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    rt.start_command("Sketch.Finish").expect("finish");
    frame(&mut rt);
    rt.start_command("Inspect.Measure").expect("measure");
    let at = rt.view_pixel([1.3, 2.0, 0.0]).expect("pixel");
    click_model(&mut rt, at, false);
    let rows = rt.build_frame_commands().measure_panel.expect("panel").rows;
    assert!(rows.contains(&"Diameter 6.000 mm".into()), "{rows:?}");
    let center = "Center Point (10.000, 20.000, 0.000) mm";
    assert!(rows.contains(&center.into()), "{rows:?}");
}
