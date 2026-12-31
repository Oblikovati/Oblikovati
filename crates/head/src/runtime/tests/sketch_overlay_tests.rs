// SPDX-License-Identifier: GPL-2.0-only
//! Hand-over of the sketch strokes to the window (#4308).

use super::sketch_tool_input_tests::{click, frame, open_sketch};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_command_core::{CurvatureCombLook, SketchOverlayPalette, SketchRenderDecline};
use oblikovati_gui::{GuiCurvatureChange, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn runtime_with_circle() -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "P"});
    super::call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let sketch = super::call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let circle = json!({
        "sketchIndex": sketch["sketchIndex"], "kind": "circle",
        "points": [[50.0, 0.0]], "radius": "20 mm"
    });
    super::call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    rt.sync_display_from_workspace().unwrap();
    rt
}

#[test]
fn the_window_gets_each_document_state_one_time() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_with_circle();
    let source = rt.take_sketch_overlay().flatten().expect("new strokes");
    let palette = SketchOverlayPalette::dark_default();
    assert!(
        !source
            .sample_display(0.01, &palette)
            .unwrap()
            .items
            .is_empty()
    );
    assert!(source.sample_hover(0.01, &palette).unwrap().is_empty());
    assert!(rt.take_sketch_overlay().is_none(), "nothing changed");

    super::call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xz"}));
    rt.sync_display_from_workspace().unwrap();
    let next = rt.take_sketch_overlay().flatten().expect("changed strokes");
    assert!(next.revision() > source.revision());
}

/// Ellipse-21: a new look of the combs draws the sketch again, and the selected curve must stay in
/// its color, which only the strokes of the cursor have.
#[test]
fn the_selection_is_drawn_again_over_new_strokes_of_the_sketch() {
    let _guard = super::lock_gui_runtime();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [0.0, 0.0]);
    click(&mut rt, [2.0, 0.0]);
    rt.start_command("Tool.Cancel").expect("end of the chain");
    click(&mut rt, [1.0, 0.0]);
    frame(&mut rt);
    drop((rt.take_sketch_overlay(), rt.take_sketch_preview()));
    assert!(rt.take_sketch_overlay().is_none() && rt.take_sketch_preview().is_none());

    let look = GuiCurvatureChange::Preview(CurvatureCombLook::default());
    rt.handle_shell_action(&GuiShellAction::CurvatureSettings(look));
    assert!(rt.take_sketch_overlay().flatten().is_some());
    assert!(rt.take_sketch_preview().flatten().is_some());
}

#[test]
fn zoom_all_shows_a_part_that_has_only_sketches() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_with_circle();
    rt.start_command("View.ZoomAll").unwrap();
    // The bounds go from the origin point at 0 cm to the far side of the circle at 52 cm.
    let target = rt.current_camera().target;
    assert!((target[0] - 26.0).abs() < 1.0, "{target:?}");
}

#[test]
fn strokes_that_are_not_drawn_are_named_in_the_status() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_with_circle();
    let before = rt.status_message.clone();
    rt.report_sketch_declines(&[]);
    assert_eq!(rt.status_message, before);
    let decline = |entity| SketchRenderDecline {
        sketch: 4,
        entity,
        cause: "lost plane".into(),
    };
    rt.report_sketch_declines(&[decline(0)]);
    assert_eq!(
        rt.status_message,
        "1 sketch item(s) not drawn: sketch 4: lost plane"
    );
    rt.report_sketch_declines(&[decline(9), decline(0)]);
    assert_eq!(
        rt.status_message,
        "2 sketch item(s) not drawn: sketch 4 entity 9: lost plane"
    );
}
