// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with XY Plane (`features/sketch3d/parallel-xy-plane`) (#4303).

use super::constraint_ops::{
    assert_status_contains, current_sketch3d, has_constraint, set_camera_view, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::GEO3_D_PARALLEL_TO_XY_PLANE;

#[given("the line is framed in an inclined view")]
fn frame_line_in_inclined_view(world: &mut BddWorld) {
    set_camera_view(
        world,
        [8.0, 6.0, 10.0],
        [0.5, 1.0, 1.5],
        "parallel-xy-inclined",
    );
}

#[when("the user clicks \"XY Parallel\" in the gallery")]
fn click_xy_parallel_in_gallery(world: &mut BddWorld) {
    start_tool(world, "XY Parallel", "XY Parallel");
}

#[then("the status prompt reads \"Select line, arc or spline\"")]
fn status_prompt_select_line_arc_or_spline(world: &mut BddWorld) {
    assert_status_contains(world, "Select line, arc or spline");
}

#[then("the visible projection of the segment changes")]
fn visible_projection_changes(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XY_PLANE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-xy-applied");
}

#[then("one command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn one_result_xy_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}
