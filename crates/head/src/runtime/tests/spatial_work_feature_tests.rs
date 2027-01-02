// SPDX-License-Identifier: GPL-2.0-only
//! The work feature commands of the 3D Sketch tab make their feature, and the sketch stays open (#4430).

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn open_sketch() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    frame(&mut rt);
    rt
}

/// The feature `name` is in the part, and the 3D sketch is still open.
fn is_made(rt: &mut Runtime, name: &str) {
    let tree = call_wire(rt, METHOD_MODEL_TREE, json!({})).to_string();
    assert!(
        tree.contains(name),
        "{name}: {tree} {}",
        rt.status_message()
    );
    assert!(rt.build_frame_commands().active_spatial_sketch.is_some());
}

#[test]
fn a_work_axis_is_made_from_picks_in_an_open_3d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch3D.WorkAxisParallelLine")
        .expect("axis");
    frame(&mut rt);
    click_at(&mut rt, [1.0, 0.0]);
    click_at(&mut rt, [2.0, 1.0]);
    rt.commit_part_panel(false).expect("OK");
    is_made(&mut rt, "Work Axis1");
}

/// A cylinder with a radius of 0.5 cm, and a view on its side; the axis of the view meets it.
fn runtime_beside_cylinder() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").expect("runtime");
    let part = json!({"type": "part", "name": "Round"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let circle = json!({
        "sketchIndex": 0, "kind": "circle", "points": [[0.0, 0.0]], "radius": "5 mm"
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    let extrude = json!({"kind": "extrude", "args": {
        "sketchIndex": 0, "profileIndex": 0, "distance": "10 mm", "operation": "new"
    }});
    call_wire(&mut rt, METHOD_FEATURES_ADD, extrude);
    frame(&mut rt);
    let view = json!({
        "eye": [0, -20, 0.5], "target": [0, 0, 0.5], "up": [0, 0, 1], "fov": 0.5,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

fn choose_plane(rt: &mut Runtime, plane: &str) {
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "planes".into(),
        value: PanelValue::Selection(vec![plane.into()]),
    });
}

#[test]
fn a_tangent_work_plane_is_made_in_an_open_3d_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_beside_cylinder();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    rt.start_command("Sketch3D.WorkPlaneTangentParallel")
        .expect("plane");
    frame(&mut rt);
    let middle = json!({"x": 960, "y": 400, "button": "left"});
    call_wire(&mut rt, METHOD_VIEWPORT_CLICK, middle);
    frame(&mut rt);
    choose_plane(&mut rt, "origin/plane/xz");
    rt.commit_part_panel(false).expect("OK");
    is_made(&mut rt, "Work Plane1");
}
