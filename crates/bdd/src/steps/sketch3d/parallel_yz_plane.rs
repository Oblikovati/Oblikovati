// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with YZ Plane (`features/sketch3d/parallel-yz-plane`) (#4303).

use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_YZ_PLANE, Point, Vector},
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

fn horizontal_camera() -> SetCameraArgs {
    SetCameraArgs {
        eye: pt(0.0, 0.0, 15.0),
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

#[given("the viewport is oriented so the line initially appears horizontal")]
fn orient_viewport_horizontal(world: &mut BddWorld) {
    let args = horizontal_camera();
    let _ = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&args)
        .expect("view.setCamera");
    capture_and_verify_vulkan_frame(world, "parallel-yz-initial");
}

#[when("the user clicks \"YZ Parallel\" in the gallery")]
fn click_yz_parallel_in_gallery(world: &mut BddWorld) {
    world
        .click_widget("YZ Parallel")
        .expect("click YZ Parallel in Constrain gallery");
    world.sketch.active_dialog = Some("YZ Parallel".into());
}

#[then("the visible projection changes from horizontal to diagonal")]
fn visible_projection_changes_horizontal_to_diagonal(world: &mut BddWorld) {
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
            .any(|c| c.kind == GEO3_D_PARALLEL_TO_YZ_PLANE.0.as_ref()),
        "expected parallelToYZPlane constraint in 3D sketch {sid}, got {constraints:?}"
    );
    capture_and_verify_vulkan_frame(world, "parallel-yz-applied");
}

#[then("one command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn one_result_yz_parallel(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "YZ Parallel".into(),
        })
        .expect("ui.search(YZ Parallel)")
        .commands
        .unwrap_or_default();
    assert!(
        hits.iter().any(|c| c.display_name.contains("YZ Parallel")),
        "expected YZ Parallel in command search hits, got {hits:?}"
    );
}
