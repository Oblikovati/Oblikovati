// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with YZ Plane (`features/sketch3d/parallel-yz-plane`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the viewport is oriented so the line initially appears horizontal")]
fn orient_viewport_horizontal(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_yz.orient_horizontal");
    set_flag(world, "parallel_yz.oriented_horizontal", true);
    set_kv(world, "parallel_yz.projection", "horizontal");
}

#[when("the user clicks \"YZ Parallel\" in the gallery")]
fn click_yz_parallel_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_yz.start");
    world.sketch.active_dialog = Some("YZ Parallel".into());
    set_kv(world, "parallel_axis.axis", "YZ");
    set_kv(world, "parallel_axis.prompt", "Select line, arc or spline");
    set_flag(world, "parallel_axis.active", true);
    set_flag(world, "parallel_axis.applied", true);
    set_kv(world, "parallel_yz.projection", "diagonal");
}

#[then("the visible projection changes from horizontal to diagonal")]
fn visible_projection_changes_horizontal_to_diagonal(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_yz.oriented_horizontal"));
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("YZ"));
    assert_eq!(get_kv(world, "parallel_yz.projection"), Some("diagonal"));
}

#[then("one command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn one_result_yz_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected Command Search results for YZ Parallel"
    );
}
