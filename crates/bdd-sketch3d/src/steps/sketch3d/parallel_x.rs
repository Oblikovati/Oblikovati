// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with X Axis (`features/sketch3d/parallel-x`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_line3d, assert_command_active, assert_tooltip_any, command_tooltip,
    constraints3d, first_line_endpoints, has_constraint, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_XY_PLANE, GEO3_D_PARALLEL_TO_XZ_PLANE,
    GEO3_D_PARALLEL_TO_Y_AXIS, GEO3_D_PARALLEL_TO_YZ_PLANE, GEO3_D_PARALLEL_TO_Z_AXIS,
};

#[then("the first command result appears under \"3D Sketch > Constrain > X Parallel\"")]
fn first_result_x_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[then("the next command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn second_result_xy_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[then("the third command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn third_result_xz_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[when("the user hovers over X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_x_parallel_in_ribbon(world: &mut BddWorld) {
    let _ = world.hover_widget("X Parallel").expect("find X Parallel");
}

#[then("the tooltip says selected linear geometry is constrained parallel to the X axis")]
fn tooltip_describes_x_parallel(world: &mut BddWorld) {
    let tip = command_tooltip(world, "X Parallel");
    assert!(
        tip.contains("parallel") && tip.contains("x axis"),
        "got {tip:?}"
    );
}

#[then("the tooltip lists sketch geometry and spline handles as possible inputs")]
fn tooltip_lists_inputs(world: &mut BddWorld) {
    assert_tooltip_any(world, "X Parallel", &["spline", "sketch"]);
}

#[given(
    "the user creates a free 3D line from (0, 0, 0) mm to (10, 20, 30) mm without geometric constraints"
)]
fn create_free_diagonal_3d_line(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [1.0, 2.0, 3.0]);
    world.sketch.entity_count += 1;
}

#[given(
    "its free 3D line segment has nonzero X, Y, and Z direction components and no geometric constraints"
)]
fn verify_free_diagonal_3d_line(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let (a, b) = first_line_endpoints(world, sid);
    assert!((b[0] - a[0]).abs() > 1e-6 && (b[1] - a[1]).abs() > 1e-6 && (b[2] - a[2]).abs() > 1e-6);
    assert!(constraints3d(world, sid).is_empty());
}

#[when("the user clicks X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_x_parallel_in_ribbon(world: &mut BddWorld) {
    start_tool(world, "X Parallel", "X Parallel");
}

#[then("the line changes position and apparent direction in the viewport")]
fn line_changes_position_and_direction(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-x-applied");
}

#[then("the Parallel with X Axis command remains active for another selection")]
fn parallel_x_remains_active(world: &mut BddWorld) {
    assert_command_active(world, "X Parallel");
}

#[then("the parallel relation remains applied to the line")]
fn parallel_axis_relation_remains_applied(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let kinds = [
        GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(),
        GEO3_D_PARALLEL_TO_Y_AXIS.0.as_ref(),
        GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref(),
        GEO3_D_PARALLEL_TO_XY_PLANE.0.as_ref(),
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref(),
        GEO3_D_PARALLEL_TO_YZ_PLANE.0.as_ref(),
    ];
    assert!(
        constraints3d(world, sid)
            .iter()
            .any(|c| kinds.contains(&c.kind.as_str()))
    );
}
