// SPDX-License-Identifier: GPL-2.0-only

//! The window gets the origin items that Start 2D Sketch offers (#4439).

use super::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiCommandState, GuiOriginPlaneKind};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime(document: &str) -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").expect("runtime");
    call_wire(&mut rt, "documents.create", json!({"type": document}));
    rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0)
        .expect("frame");
    rt
}

fn state(rt: &mut Runtime) -> GuiCommandState {
    rt.build_frame_commands()
}

/// Longest side of an outline in pixels.
fn width(outline: [[i32; 2]; 4]) -> i32 {
    let xs = outline.map(|corner| corner[0]);
    xs.iter().max().unwrap() - xs.iter().min().unwrap()
}

#[test]
fn an_empty_part_offers_three_planes_and_three_axes() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let found = state(&mut runtime("part"));
    let kinds: Vec<_> = found.origin_planes.iter().map(|plane| plane.kind).collect();
    let expected = [
        GuiOriginPlaneKind::Xy,
        GuiOriginPlaneKind::Xz,
        GuiOriginPlaneKind::Yz,
    ];
    assert_eq!(kinds, expected);
    assert!(
        found
            .origin_planes
            .iter()
            .all(|p| p.picker_corners == p.corners)
    );
    let labels: Vec<_> = found.origin_axes.iter().map(|axis| axis.label).collect();
    assert_eq!(labels, ["X Axis", "Y Axis", "Z Axis"]);
    let center = found.origin_center.expect("center");
    let [start, end] = found.origin_axes[0].ends;
    assert!(
        (start[0] + end[0] - 2 * center[0]).abs() <= 2,
        "the axis goes through the center"
    );
}

#[test]
fn a_drawing_and_an_open_sketch_have_no_origin_items() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    assert!(state(&mut runtime("drawing")).origin_planes.is_empty());
    let mut part = runtime("part");
    part.start_sketch_on_plane("XY").expect("sketch");
    let sketching = state(&mut part);
    assert!(sketching.origin_planes.is_empty() && sketching.origin_axes.is_empty());
}

#[test]
fn an_assembly_offers_its_origin_items() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    assert_eq!(state(&mut runtime("assembly")).origin_planes.len(), 3);
}

#[test]
fn the_items_follow_the_size_of_the_model() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime("part");
    rt.frame.scene_bounds = Some([[-20.0, -20.0, 0.0], [20.0, 20.0, 1.0]]);
    let found = state(&mut rt);
    let plane = found.origin_planes[0];
    assert!(width(plane.automatic_corners) > 3 * width(plane.corners));
    assert!(width(plane.picker_corners) > 3 * width(plane.corners));
    let axis = found.origin_axes[2];
    assert_ne!(axis.ends, axis.automatic_ends);
}
