// SPDX-License-Identifier: GPL-2.0-only
//! `view.setClippingPlanes` must change the scene that the desktop window draws.

use super::call_wire;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_BREP_CREATE_PRIMITIVE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
    METHOD_VIEW_SET_CLIPPING_PLANES,
};
use oblikovati_viewport::SECTION_CAP_COLOR;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

/// A runtime that shows one 2 cm cube with its lower corner at the origin.
fn runtime_with_cube() -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Clip"}),
    );
    let cube = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
    let handle = call_wire(&mut rt, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, base);
    rt.sync_display_from_workspace().unwrap();
    rt
}

fn clip(rt: &mut DesktopRuntime<MemoryDocumentFiles>, args: Value) -> ([f32; 2], usize) {
    call_wire(rt, METHOD_VIEW_SET_CLIPPING_PLANES, args);
    assert!(
        rt.sync_display_from_workspace().unwrap(),
        "a new plane set must refresh the scene"
    );
    let triangles = &rt.current_scene().triangles;
    let xs = triangles.iter().flat_map(|t| t.positions).map(|p| p[0]);
    let range = xs.fold([f32::MAX, f32::MIN], |[lo, hi], x| [lo.min(x), hi.max(x)]);
    let caps = triangles.iter().filter(|t| t.color == SECTION_CAP_COLOR);
    (range, caps.count())
}

#[test]
fn live_planes_clip_flip_cap_and_clear_the_displayed_scene() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_cube();
    let plane =
        |flipped: bool| json!({"origin": [0.5, 0, 0], "normal": [1, 0, 0], "flipped": flipped});

    let (range, caps) = clip(&mut rt, json!({"planes": [plane(false)]}));
    assert_eq!((range, caps), ([0.0, 0.5], 0));
    let (range, caps) = clip(
        &mut rt,
        json!({"planes": [plane(true)], "capVisible": true}),
    );
    assert_eq!(range, [0.5, 2.0]);
    assert!(caps > 0, "capVisible must close the cut");
    let (range, caps) = clip(&mut rt, json!({}));
    assert_eq!((range, caps), ([0.0, 2.0], 0));
}
