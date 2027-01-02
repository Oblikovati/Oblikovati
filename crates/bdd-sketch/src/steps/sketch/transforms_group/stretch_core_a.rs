// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (core_steps part a) (#4306).

use super::{
    ops, rotate_picks, rotate_state, rotate_tool, shift_precise, shift_tool, stretch_shape,
    stretch_tool::{self, STRETCH},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("constraint-removal policy is set to Prompt")]
fn geom_policy_prompt(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
}

#[given("the rectangle has a vertical right edge joined to horizontal edges")]
fn rect_has_right_edge(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
}

#[when("Stretch selects the right edge and its lower-right junction as base")]
fn select_right_edge_and_base(world: &mut BddWorld) {
    stretch_tool::pick_right_edge(world);
}

#[when("No is chosen for removing geometric constraints")]
fn choose_no_geom(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
    stretch_tool::is_at_end_point(world);
}

#[when("a point 5 mm to the right of the base is clicked")]
fn click_5mm_right_of_base(world: &mut BddWorld) {
    shift_tool::pick_end(world, [0.5, 0.0]);
}

#[then("geometry selection returns with the vertical boundary farther right")]
fn geom_returns_right_boundary_farther(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::moved_with_joints(world);
}

#[then("the connected horizontal segment is visibly longer")]
fn connected_horiz_longer(world: &mut BddWorld) {
    stretch_shape::rectangle_is_wider(world);
}

#[then("the accepted geometry remains")]
fn accepted_geometry_remains(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[given("Stretch is selecting geometry with Precise Input enabled")]
fn stretch_selecting_precise(world: &mut BddWorld) {
    stretch_tool::open(world, true, true);
    shift_tool::asks_for_geometry(world, STRETCH);
}

#[then("coordinate fields are not yet displayed")]
fn coord_fields_not_displayed(world: &mut BddWorld) {
    shift_precise::is_closed(world);
    shift_tool::asks_for_geometry(world, STRETCH);
}

#[when("the standalone diagonal and its lower-left endpoint as base are selected")]
fn select_diag_and_lower_left_base(world: &mut BddWorld) {
    rotate_picks::only_diagonal(world);
    stretch_tool::pick_end_of_diagonal(world, false);
}

#[then("the endpoint prompt, triad, X and Y toolbar and reset controls appear")]
fn endpoint_prompt_and_toolbar_appear(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, STRETCH);
    shift_precise::choose_mode(world, shift_precise::XY);
    expect::text_shown(world, &["Reset to Origin", "Reposition Triad"]);
    let base = rotate_state::picks(world).center;
    shift_precise::triad_is_at(world, base);
}

#[when("X=5 and Y=0 are entered and Escape is pressed")]
fn enter_x5_y0_escape(world: &mut BddWorld) {
    shift_precise::type_pair(world, shift_precise::XY, ["5", "0"]);
    stretch_tool::preview_is_at(world, [0.5, 0.0]);
    ops::tap_key(world, "Escape");
}

#[then("the preview is discarded")]
fn preview_discarded(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}

#[given(
    "the user opens Stretch, enables Precise Input, disables optimization and cancels the command"
)]
fn open_precise_no_opt_cancel(world: &mut BddWorld) {
    stretch_tool::open(world, true, false);
    ops::tap_key(world, "Escape");
    stretch_tool::is_closed(world);
}

#[given("the standalone line starts at its lower location")]
fn standalone_line_lower(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    rotate_state::is_at(world, 0);
}

#[when("Stretch reopens")]
fn stretch_reopens(world: &mut BddWorld) {
    shift_tool::open(world, STRETCH);
}

#[then("Precise Input is retained checked and optimization unchecked")]
fn precise_retained_opt_unchecked(world: &mut BddWorld) {
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], true);
    rotate_tool::options_are(world, &[rotate_tool::OPTIMIZE], false);
}

#[when(
    "the same line and its lower-left endpoint at the sketch origin are selected as geometry and base"
)]
fn select_same_line_origin_base(world: &mut BddWorld) {
    rotate_picks::only_diagonal(world);
    stretch_tool::pick_base(world, rotate_picks::ORIGIN);
    stretch_tool::is_at_end_point(world);
}

#[when("X=5 and Y=0 are entered and Return pressed")]
fn enter_x5_y0_return(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::XY);
    shift_precise::accept_pair(world, shift_precise::XY, ["5", "0"]);
    shift_tool::typed(world, [0.5, 0.0]);
}

#[then("Stretch returns to geometry selection with the line displaced upward")]
fn stretch_returns_displaced(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    shift_tool::is_moved(world);
    stretch_tool::went_up(world);
}

#[then("the accepted displacement remains")]
fn accepted_displacement_remains(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[when("Undo and immediate Redo are invoked")]
fn undo_and_immediate_redo(world: &mut BddWorld) {
    ops::undo(world);
    rotate_state::is_at(world, 1);
    ops::redo(world);
}

#[then("the lower and upper positions respectively return")]
fn lower_and_upper_return(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given("Stretch is open with Precise Input and Optimize for Single Selection unchecked")]
fn stretch_open_both_unchecked(world: &mut BddWorld) {
    stretch_tool::open(world, false, false);
}

#[when(
    "the user drags a right-to-left crossing box around only the isolated line's right endpoint"
)]
fn drag_crossing_around_right_endpoint(world: &mut BddWorld) {
    stretch_tool::drag_box_around_end(world);
}

#[when("the settled state is observed")]
fn settled_state_observed(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
}

#[then("no selected highlight appears")]
#[then("no selection highlight appears")]
fn no_selection_highlight(world: &mut BddWorld) {
    let selected = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection")
        .count;
    assert_eq!(
        selected, 0,
        "expected no selected highlight, got {selected}"
    );
}
