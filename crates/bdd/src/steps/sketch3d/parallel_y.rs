// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with Y Axis (`features/sketch3d/parallel-y`) (#4303).

use super::constraint_ops::{
    assert_command_active, command_tooltip, constraints3d, current_sketch3d, first_line_endpoints,
    has_constraint, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::GEO3_D_PARALLEL_TO_Y_AXIS;

#[then("the first command result appears under \"3D Sketch > Constrain > Y Parallel\"")]
fn first_result_y_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[then("the third command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn third_result_yz_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[when("the user hovers over Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_y_parallel_in_ribbon(world: &mut BddWorld) {
    let _ = world.hover_widget("Y Parallel").expect("find Y Parallel");
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Y axis")]
fn tooltip_describes_y_parallel(world: &mut BddWorld) {
    let tip = command_tooltip(world, "Y Parallel");
    assert!(
        tip.contains("parallel") && tip.contains("y axis"),
        "got {tip:?}"
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Y reference")]
fn verify_free_3d_line_not_parallel_to_y(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    let (a, b) = first_line_endpoints(world, sid);
    assert!((b[0] - a[0]).abs() > 1e-6 || (b[2] - a[2]).abs() > 1e-6);
    assert!(constraints3d(world, sid).is_empty());
}

#[when("the user clicks Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_y_parallel_in_ribbon(world: &mut BddWorld) {
    start_tool(world, "Y Parallel", "Y Parallel");
}

#[then("the line appears vertical in the captured view after changing position")]
fn line_appears_vertical_after_moving(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_Y_AXIS.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-y-applied");
}

#[then("the Parallel with Y Axis command remains active for another selection")]
fn parallel_y_remains_active(world: &mut BddWorld) {
    assert_command_active(world, "Y Parallel");
}
