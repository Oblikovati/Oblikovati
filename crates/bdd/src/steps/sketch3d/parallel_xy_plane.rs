// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with XY Plane (`features/sketch3d/parallel-xy-plane`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_XY_PLANE, Point, Vector},
    wire::{SearchCommandsArgs, SetCameraArgs, Sketch3DArgs},
};

fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .last()
        .expect("expected an active 3D sketch")
        .index
}

fn pt(x: f64, y: f64, z: f64) -> Point {
    Point { x, y, z }
}

fn inclined_camera() -> SetCameraArgs {
    SetCameraArgs {
        eye: pt(8.0, 6.0, 10.0),
        target: pt(0.5, 1.0, 1.5),
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: 45.0,
        ..Default::default()
    }
}

#[given("the line is framed in an inclined view")]
fn frame_line_in_inclined_view(world: &mut BddWorld) {
    let args = inclined_camera();
    let _ = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&args)
        .expect("view.setCamera");
    capture_and_verify_vulkan_frame(world, "parallel-xy-inclined");
}

#[when("the user clicks \"XY Parallel\" in the gallery")]
fn click_xy_parallel_in_gallery(world: &mut BddWorld) {
    world
        .click_widget("XY Parallel")
        .expect("click XY Parallel in Constrain gallery");
    world.sketch.active_dialog = Some("XY Parallel".into());
}

#[then("the status prompt reads \"Select line, arc or spline\"")]
fn status_prompt_select_line_arc_or_spline(world: &mut BddWorld) {
    let text = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        text.contains("Select line, arc or spline"),
        "expected status prompt \"Select line, arc or spline\", got {text:?}"
    );
}

#[then("the visible projection of the segment changes")]
fn visible_projection_changes(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        constraints
            .iter()
            .any(|c| c.kind == GEO3_D_PARALLEL_TO_XY_PLANE.0.as_ref()),
        "expected parallelToXYPlane constraint in 3D sketch {sid}, got {constraints:?}"
    );
    capture_and_verify_vulkan_frame(world, "parallel-xy-applied");
}

#[then("one command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn one_result_xy_parallel(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "XY Parallel".into(),
        })
        .expect("ui.search(XY Parallel)")
        .commands
        .unwrap_or_default();
    assert!(
        hits.iter().any(|c| c.display_name.contains("XY Parallel")),
        "expected XY Parallel in command search hits, got {hits:?}"
    );
}
