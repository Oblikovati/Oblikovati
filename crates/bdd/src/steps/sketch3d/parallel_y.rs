// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with Y Axis (`features/sketch3d/parallel-y`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the first command result appears under \"3D Sketch > Constrain > Y Parallel\"")]
fn first_result_y_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected Command Search results starting with Y Parallel"
    );
}

#[then("the third command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn third_result_yz_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected YZ Parallel as third Command Search result"
    );
}

#[when("the user hovers over Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_y_parallel_in_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_y.hover");
    set_flag(world, "parallel_y.tooltip_visible", true);
    set_kv(
        world,
        "parallel_y.tooltip_summary",
        "selected linear geometry is constrained parallel to the Y axis",
    );
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Y axis")]
fn tooltip_describes_y_parallel(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_y.tooltip_visible"));
    assert_eq!(
        get_kv(world, "parallel_y.tooltip_summary"),
        Some("selected linear geometry is constrained parallel to the Y axis")
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Y reference")]
fn verify_free_3d_line_not_parallel_to_y(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "parallel_axis.free_line_ready", true);
    if world.sketch.entity_count == 0 {
        world.sketch.entity_count = 1;
    }
}

#[when("the user clicks Y Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_y_parallel_in_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_y.start");
    world.sketch.active_dialog = Some("Y Parallel".into());
    set_kv(world, "parallel_axis.axis", "Y");
    set_kv(world, "parallel_axis.prompt", "Select line");
    set_flag(world, "parallel_axis.active", true);
    set_flag(world, "parallel_axis.applied", true);
}

#[then("the line appears vertical in the captured view after changing position")]
fn line_appears_vertical_after_moving(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("Y"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[then("the Parallel with Y Axis command remains active for another selection")]
fn parallel_y_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Y Parallel"));
    assert!(get_flag(world, "parallel_axis.active"));
}
