// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (multi_steps) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the viewport shows both curves, the rectangle and an empty target 50 pixels right of the diagonal lower endpoint"
)]
fn frame_two_curves(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Stretch, turns off Optimize for Single Selection and Precise Input, and sets the geometric constraint policy to Prompt"
)]
fn open_stretch_multi_prompt(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the diagonal and horizontal curves are clicked in succession")]
fn click_diag_and_horiz(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("both are selected and geometry selection remains active")]
fn both_selected_geom_active(_world: &mut BddWorld) {
    expect::not_implemented("both are selected and geometry selection remains active");
}

#[when("Base Point and the diagonal lower endpoint are chosen")]
fn base_and_diag_lower(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the user answers No to the geometric-constraint question")]
fn answer_no_geom_q(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the target 50 screen pixels to the right of the base is clicked")]
fn click_50px_right(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("geometry selection returns with both curves displaced right")]
fn both_curves_displaced_right(_world: &mut BddWorld) {
    expect::not_implemented("geometry selection returns with both curves displaced right");
}

#[then("the rectangle right boundary moves right while its left stays visibly fixed")]
fn rect_right_moves_left_fixed(_world: &mut BddWorld) {
    expect::not_implemented(
        "the rectangle right boundary moves right while its left stays visibly fixed",
    );
}

#[when("Done, Undo, Redo and Undo are invoked")]
fn done_undo_redo_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("accepted and baseline states alternate")]
fn accepted_and_baseline_alternate(_world: &mut BddWorld) {
    expect::not_implemented("accepted and baseline states alternate");
}
