// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with YZ Plane (`features/sketch3d/parallel-yz-plane`) (#4303).

use super::constraint_ops::{current_sketch3d, has_constraint, set_camera_view, start_tool};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::GEO3_D_PARALLEL_TO_YZ_PLANE;

#[given("the viewport is oriented so the line initially appears horizontal")]
fn orient_viewport_horizontal(world: &mut BddWorld) {
    set_camera_view(
        world,
        [0.0, 0.0, 15.0],
        [0.5, 1.0, 1.5],
        "parallel-yz-initial",
    );
}

#[when("the user clicks \"YZ Parallel\" in the gallery")]
fn click_yz_parallel_in_gallery(world: &mut BddWorld) {
    start_tool(world, "YZ Parallel", "YZ Parallel");
}

#[then("the visible projection changes from horizontal to diagonal")]
fn visible_projection_changes_horizontal_to_diagonal(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_YZ_PLANE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-yz-applied");
}

#[then("one command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn one_result_yz_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}
