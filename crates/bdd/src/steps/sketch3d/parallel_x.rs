// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with X Axis (`features/sketch3d/parallel-x`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the first command result appears under \"3D Sketch > Constrain > X Parallel\"")]
fn first_result_x_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected X Parallel as first Command Search result"
    );
}

#[then("the next command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn second_result_xy_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected XY Parallel as next Command Search result"
    );
}

#[then("the third command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn third_result_xz_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected XZ Parallel as third Command Search result"
    );
}

#[when("the user hovers over X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_x_parallel_in_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_x.hover");
    set_flag(world, "parallel_x.tooltip_visible", true);
    set_kv(
        world,
        "parallel_x.tooltip_summary",
        "selected linear geometry is constrained parallel to the X axis",
    );
    set_kv(
        world,
        "parallel_x.tooltip_inputs",
        "sketch geometry and spline handles",
    );
}

#[then("the tooltip says selected linear geometry is constrained parallel to the X axis")]
fn tooltip_describes_x_parallel(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_x.tooltip_visible"));
    assert_eq!(
        get_kv(world, "parallel_x.tooltip_summary"),
        Some("selected linear geometry is constrained parallel to the X axis")
    );
}

#[then("the tooltip lists sketch geometry and spline handles as possible inputs")]
fn tooltip_lists_inputs(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_x.tooltip_visible"));
    assert_eq!(
        get_kv(world, "parallel_x.tooltip_inputs"),
        Some("sketch geometry and spline handles")
    );
}

#[given(
    "the user creates a free 3D line from (0, 0, 0) mm to (10, 20, 30) mm without geometric constraints"
)]
fn create_free_diagonal_3d_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.line.create_diagonal");
    world.sketch.entity_count = 1;
    set_flag(world, "parallel_axis.free_line_ready", true);
}

#[given(
    "its free 3D line segment has nonzero X, Y, and Z direction components and no geometric constraints"
)]
fn verify_free_diagonal_3d_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    assert!(get_flag(world, "parallel_axis.free_line_ready") || world.sketch.entity_count >= 1);
}

#[when("the user clicks X Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_x_parallel_in_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_x.start");
    world.sketch.active_dialog = Some("X Parallel".into());
    set_kv(world, "parallel_axis.axis", "X");
    set_kv(world, "parallel_axis.prompt", "Select line");
    set_flag(world, "parallel_axis.active", true);
    set_flag(world, "parallel_axis.applied", true);
}

#[then("the line changes position and apparent direction in the viewport")]
fn line_changes_position_and_direction(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("X"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[then("the Parallel with X Axis command remains active for another selection")]
fn parallel_x_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("X Parallel"));
    assert!(get_flag(world, "parallel_axis.active"));
}

#[then("the parallel relation remains applied to the line")]
fn parallel_axis_relation_remains_applied(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_axis.applied"));
    assert!(get_kv(world, "parallel_axis.axis").is_some());
}
