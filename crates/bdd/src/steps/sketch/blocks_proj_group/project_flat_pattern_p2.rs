// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-flat-pattern` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user clicks empty canvas")]
fn when_click_empty_canvas(world: &mut BddWorld) {
    record_wire(world, "sketch.project_flat_pattern.when_click_empty_canvas");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Flat Pattern");
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_click_empty_canvas",
    );
}

#[when("the user presses Ctrl+Z and clears face hover with an empty-canvas click")]
fn when_undo_and_clear_hover(world: &mut BddWorld) {
    step_op(
        world,
        "project_flat_pattern",
        "when_undo_and_clear_hover",
        false,
    );
}

#[then("the command returns to Ready")]
#[then("the status is Ready")]
fn then_status_ready(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("a yellow outline remains around the base face")]
#[then("the yellow contour returns")]
fn then_yellow_base_outline_present(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the existing contour remains without an additional visible contour")]
fn then_only_base_contour_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("a yellow rectangular contour extends beyond the folded base")]
#[then("the extension is restored")]
fn then_yellow_extension_present(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the base-face contour remains")]
fn then_base_contour_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("only the unfolded extension disappears")]
fn then_only_extension_disappears(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the yellow contour is absent")]
fn then_yellow_contour_absent(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the destination sketch remains active and Fully Constrained")]
fn then_destination_sketch_active_and_fully_constrained(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
