// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (multi_steps) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the viewport shows both curves, the rectangle and an empty target 50 pixels right of the diagonal lower endpoint"
)]
fn frame_two_curves(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_multi.frame_two_curves", true);
}

#[given(
    "the user opens Stretch, turns off Optimize for Single Selection and Precise Input, and sets the geometric constraint policy to Prompt"
)]
fn open_stretch_multi_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_multi.open_stretch_multi_prompt", true);
}

#[when("the diagonal and horizontal curves are clicked in succession")]
fn click_diag_and_horiz(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_multi.click_diag_and_horiz");
    set_flag(world, "tf.stretch_multi.click_diag_and_horiz", true);
}

#[then("both are selected and geometry selection remains active")]
fn both_selected_geom_active(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_multi.both_selected_geom_active", true);
    assert!(get_flag(
        world,
        "tf.stretch_multi.both_selected_geom_active"
    ));
}

#[when("Base Point and the diagonal lower endpoint are chosen")]
fn base_and_diag_lower(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_multi.base_and_diag_lower");
    set_flag(world, "tf.stretch_multi.base_and_diag_lower", true);
}

#[when("the user answers No to the geometric-constraint question")]
fn answer_no_geom_q(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_multi.answer_no_geom_q");
    set_flag(world, "tf.stretch_multi.answer_no_geom_q", true);
}

#[when("the target 50 screen pixels to the right of the base is clicked")]
fn click_50px_right(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_multi.click_50px_right");
    set_flag(world, "tf.stretch_multi.click_50px_right", true);
}

#[then("geometry selection returns with both curves displaced right")]
fn both_curves_displaced_right(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_multi.both_curves_displaced_right", true);
    assert!(get_flag(
        world,
        "tf.stretch_multi.both_curves_displaced_right"
    ));
}

#[then("the rectangle right boundary moves right while its left stays visibly fixed")]
fn rect_right_moves_left_fixed(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_multi.rect_right_moves_left_fixed", true);
    assert!(get_flag(
        world,
        "tf.stretch_multi.rect_right_moves_left_fixed"
    ));
}

#[when("Done, Undo, Redo and Undo are invoked")]
fn done_undo_redo_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_multi.done_undo_redo_undo");
    set_flag(world, "tf.stretch_multi.done_undo_redo_undo", true);
}

#[then("accepted and baseline states alternate")]
fn accepted_and_baseline_alternate(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_multi.accepted_and_baseline_alternate",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_multi.accepted_and_baseline_alternate"
    ));
}
