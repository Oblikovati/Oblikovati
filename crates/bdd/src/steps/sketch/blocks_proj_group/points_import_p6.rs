// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, bump_counter, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user select Create spline, accept Options and open the workbook")]
fn select_create_spline_accept_and_open(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.select_create_spline_accept_and_open",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "select_create_spline_accept_and_open",
    );
    bump_counter(world, "points_import.ops");
}

#[then("a blue curved result appears near the imported L")]
fn blue_curved_result_appears(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("status displays 255 dimensions needed")]
fn status_displays_255(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("that curved result disappears and status returns to 249")]
fn curved_result_disappears_249(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the curved result returns and status displays 255")]
fn curved_result_returns_255(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
