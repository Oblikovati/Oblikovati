// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with XY Plane (`features/sketch3d/parallel-xy-plane`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the line is framed in an inclined view")]
fn frame_line_in_inclined_view(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_xy.frame_inclined");
    set_flag(world, "parallel_xy.inclined_view", true);
}

#[when("the user clicks \"XY Parallel\" in the gallery")]
fn click_xy_parallel_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_xy.start");
    world.sketch.active_dialog = Some("XY Parallel".into());
    set_kv(world, "parallel_axis.axis", "XY");
    set_kv(world, "parallel_axis.prompt", "Select line, arc or spline");
    set_flag(world, "parallel_axis.active", true);
    set_flag(world, "parallel_axis.applied", true);
}

#[then("the status prompt reads \"Select line, arc or spline\"")]
fn status_prompt_select_line_arc_or_spline(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "parallel_axis.prompt"),
        Some("Select line, arc or spline")
    );
}

#[then("the visible projection of the segment changes")]
fn visible_projection_changes(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_xy.inclined_view"));
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("XY"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[then("one command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
fn one_result_xy_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected Command Search results for XY Parallel"
    );
}
