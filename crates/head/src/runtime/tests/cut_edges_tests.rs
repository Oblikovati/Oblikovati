// SPDX-License-Identifier: GPL-2.0-only
//! Project Cut Edges and Slice Graphics work at the plane of the open sketch (#4430).

use super::call_wire;
use crate::runtime::{DesktopRuntime, cut_edges::PROJECT_CUT_EDGES, live_clipping::SLICE_GRAPHICS};
use oblikovati_api::wire::{
    METHOD_BREP_CREATE_PRIMITIVE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
    METHOD_SKETCH_CREATE, METHOD_SKETCH_ENTITIES, METHOD_SKETCH_EXIT_EDIT,
};
use oblikovati_gui::GuiConstraintDialogKind;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A sketch on the XZ plane is open, and the part has a cube of 2 cm from the corner `low`.
fn sketch_and_cube(low: f64) -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Cut"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let high = low + 2.0;
    let cube = json!({"kind": "block", "min": [low, low, low], "max": [high, high, high]});
    let handle = call_wire(&mut rt, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, base);
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xz"}));
    rt
}

fn line_count(rt: &mut Runtime) -> usize {
    let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
    let rows = listed["entities"].as_array().expect("entities");
    rows.iter().filter(|row| row["kind"] == "line").count()
}

#[test]
fn the_edges_of_the_cut_go_onto_the_sketch_at_once() {
    let _lease = crate::test_context::acquire();
    let mut rt = sketch_and_cube(-1.0);
    rt.start_command(PROJECT_CUT_EDGES).expect("the command");
    assert_eq!(line_count(&mut rt), 4);
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.frame.constraint_dialog.is_none());
}

#[test]
fn a_plane_outside_of_the_solid_opens_a_notice() {
    let _lease = crate::test_context::acquire();
    let mut rt = sketch_and_cube(1.0);
    rt.start_command(PROJECT_CUT_EDGES).expect("the command");
    let sketch = rt.active_sketch().expect("an open sketch");
    let shown = rt.frame.constraint_dialog.map(|dialog| dialog.kind);
    assert_eq!(shown, Some(GuiConstraintDialogKind::NoCutEdges(sketch)));
    assert_eq!(line_count(&mut rt), 0);
}

#[test]
fn slice_graphics_cuts_at_the_sketch_until_the_sketch_closes() {
    let _lease = crate::test_context::acquire();
    let mut rt = sketch_and_cube(-1.0);
    let planes = |rt: &Runtime| {
        let (view, _) = rt.workspace().live_clipping();
        view.planes.iter().flatten().count()
    };
    for expected in [1, 0, 1] {
        rt.start_command(SLICE_GRAPHICS).expect("the command");
        assert_eq!(planes(&rt), expected);
    }
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({"sketchIndex": 0}));
    rt.sync_display_from_workspace().expect("the scene");
    assert_eq!(planes(&rt), 0);
    assert!(rt.start_command(SLICE_GRAPHICS).is_err(), "no open sketch");
}

#[test]
fn slice_graphics_hides_the_side_of_the_user() {
    let _lease = crate::test_context::acquire();
    let mut rt = sketch_and_cube(-1.0);
    for y in [-20.0, 20.0] {
        rt.current_camera.eye = [0.0, y, 0.0];
        rt.start_command(SLICE_GRAPHICS).expect("the command");
        let cut = rt.workspace().live_clipping().0.planes.clone();
        let cut = cut.expect("a plane").remove(0);
        assert!(cut.normal.y * y > 0.0, "eye at {y}: {:?}", cut.normal);
        rt.start_command(SLICE_GRAPHICS).expect("the command");
    }
}
