// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (multi_steps) (#4306).

use super::{
    ops, rotate_picks, rotate_state, rotate_tool, shift_tool, stretch_shape,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{expect, sketch::trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the viewport shows both curves, the rectangle and an empty target 50 pixels right of the diagonal lower endpoint"
)]
fn frame_two_curves(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 6);
}

#[given(
    "the user opens Stretch, turns off Optimize for Single Selection and Precise Input, and sets the geometric constraint policy to Prompt"
)]
fn open_stretch_multi_prompt(world: &mut BddWorld) {
    stretch_tool::open(world, false, false);
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
}

#[when("the diagonal and horizontal curves are clicked in succession")]
fn click_diag_and_horiz(world: &mut BddWorld) {
    let pair = rotate_picks::pair(world);
    stretch_tool::pick_curves(world, &pair);
}

#[then("both are selected and geometry selection remains active")]
fn both_selected_geom_active(world: &mut BddWorld) {
    expect::selected(world, 2);
    expect::status(world, &["Select more geometry"]);
}

#[when("Base Point and the diagonal lower endpoint are chosen")]
fn base_and_diag_lower(world: &mut BddWorld) {
    stretch_tool::pick_end_of_diagonal(world, false);
}

#[when("the user answers No to the geometric-constraint question")]
fn answer_no_geom_q(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
    stretch_tool::is_at_end_point(world);
}

#[when("the target 50 screen pixels to the right of the base is clicked")]
fn click_50px_right(world: &mut BddWorld) {
    stretch_tool::pick_end_pixels(world, [50.0, 0.0]);
}

#[then("geometry selection returns with both curves displaced right")]
fn both_curves_displaced_right(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    shift_tool::is_moved_with_others(world);
}

#[then("the rectangle right boundary moves right while its left stays visibly fixed")]
fn rect_right_moves_left_fixed(world: &mut BddWorld) {
    stretch_shape::rectangle_is_wider(world);
    trace::keeps_a_point(world);
}

#[when("Done, Undo, Redo and Undo are invoked")]
fn done_undo_redo_undo(world: &mut BddWorld) {
    stretch_tool::finish(world);
    ops::undo(world);
    rotate_state::is_at(world, 1);
    ops::redo(world);
    rotate_state::is_at(world, 0);
    ops::undo(world);
}

#[then("accepted and baseline states alternate")]
fn accepted_and_baseline_alternate(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}
