// SPDX-License-Identifier: GPL-2.0-only
//! What the view, the window, and a pick get from the client graphics (#4389).

use super::{call_wire, dummy_capture};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{COLORMAP_VIRIDIS, ORTHOGRAPHIC_PROJECTION},
    wire::*,
};
use oblikovati_viewport::ViewportGraphicShape;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn frame(rt: &mut Runtime) -> Vec<String> {
    let output = rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let widgets = output.accessible_widgets.into_iter();
    widgets.map(|widget| widget.label).collect()
}

/// Look down on a 2 cm cube at the origin.
fn runtime_over_cube() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Seen"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let cube = json!({"kind": "block", "min": [-1, -1, -1], "max": [1, 1, 1]});
    let handle = call_wire(&mut rt, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, base);
    frame(&mut rt);
    let view = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

/// A large triangle at height `z`.
fn show_triangle(rt: &mut Runtime, z: f64) {
    let corners = [-2.0, -2.0, z, 2.0, -2.0, z, 0.0, 2.0, z];
    let primitive = json!({"kind": "triangles", "coordinates": corners});
    let node = json!({"id": "mesh", "selectable": true, "primitives": [primitive]});
    let group = json!({"clientId": "fea", "nodes": [node]});
    call_wire(rt, METHOD_CLIENT_GRAPHICS_SET, group);
}

fn pick(rt: &mut Runtime, accepts: Value) -> Vec<ViewportPickedEvent> {
    let pick = json!({"pickId": "p", "accepts": accepts});
    call_wire(rt, METHOD_INTERACTION_BEGIN_PICK, pick);
    let click = json!({"x": 660, "y": 400, "button": "left"});
    call_wire(rt, METHOD_VIEWPORT_CLICK, click);
    frame(rt);
    let events = rt.take_viewport_pick_events();
    if events.is_empty() {
        let cancel = json!({"pickId": "p"});
        call_wire(rt, METHOD_INTERACTION_CANCEL_PICK, cancel);
        rt.take_viewport_pick_events();
    }
    events
}

#[test]
fn the_view_gets_the_graphics_again_only_after_a_change() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    assert_eq!(rt.take_client_graphics(), Some(Vec::new()));
    show_triangle(&mut rt, 1.0);
    let shown = rt.take_client_graphics().expect("the new graphics");
    assert_eq!(shown.len(), 1);
    assert_eq!(rt.take_client_graphics(), None);

    let plane = json!({"origin": [0, 0, 0], "normal": [0, 1, 0]});
    let planes = json!({"planes": [plane], "capVisible": false});
    call_wire(&mut rt, METHOD_VIEW_SET_CLIPPING_PLANES, planes);
    let cut = rt.take_client_graphics().expect("the cut graphics");
    let ViewportGraphicShape::Triangles(cut) = &cut[0].shape else {
        panic!("expected triangles, got {cut:?}")
    };
    assert!(cut.iter().flatten().all(|corner| corner.at[1] <= 0.0));
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    assert_eq!(rt.take_client_graphics(), Some(Vec::new()));
}

#[test]
fn a_pick_gives_the_client_the_node_and_the_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    show_triangle(&mut rt, 1.0);
    for accepts in [json!([]), json!(["clientGraphics"])] {
        let events = pick(&mut rt, accepts);
        let event = events.first().expect("the graphic is on the face");
        let named = (event.client_graphics_id.as_str(), event.node_id.as_str());
        assert_eq!(named, ("fea", "mesh"));
        assert!((event.point[2] - 1.0).abs() < 1e-9, "{event:?}");
        assert!(event.face_key.is_empty());
    }
    let face = pick(&mut rt, json!(["face"]));
    assert!(face[0].client_graphics_id.is_empty() && !face[0].face_key.is_empty());

    show_triangle(&mut rt, 0.0);
    assert!(pick(&mut rt, json!(["clientGraphics"])).is_empty());
    assert_eq!(rt.take_viewport_pick_events().len(), 0);
    assert!(!pick(&mut rt, json!([]))[0].face_key.is_empty());
}

#[test]
fn a_legend_is_a_card_in_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_cube();
    let legend = json!({"id": "s", "title": "Stress", "unit": "MPa", "min": 0, "max": 250,
        "mapperName": COLORMAP_VIRIDIS});
    call_wire(
        &mut rt,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        json!({"legend": legend}),
    );
    frame(&mut rt);
    assert!(frame(&mut rt).iter().any(|label| label == "Stress [MPa]"));
    let mut capture = dummy_capture;
    rt.dispatch_wire(
        METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
        br#"{"id":"s"}"#,
        &mut capture,
    )
    .unwrap();
    assert!(!frame(&mut rt).iter().any(|label| label == "Stress [MPa]"));
}
