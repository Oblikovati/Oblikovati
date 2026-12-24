// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (core_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("constraint-removal policy is set to Prompt")]
fn geom_policy_prompt(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the rectangle has a vertical right edge joined to horizontal edges")]
fn rect_has_right_edge(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Stretch selects the right edge and its lower-right junction as base")]
fn select_right_edge_and_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("No is chosen for removing geometric constraints")]
fn choose_no_geom(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("a point 5 mm to the right of the base is clicked")]
fn click_5mm_right_of_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("geometry selection returns with the vertical boundary farther right")]
fn geom_returns_right_boundary_farther(_world: &mut BddWorld) {
    expect::not_implemented("geometry selection returns with the vertical boundary farther right");
}

#[then("the connected horizontal segment is visibly longer")]
fn connected_horiz_longer(_world: &mut BddWorld) {
    expect::not_implemented("the connected horizontal segment is visibly longer");
}

#[then("the accepted geometry remains")]
fn accepted_geometry_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted geometry remains");
}

#[given("Stretch is selecting geometry with Precise Input enabled")]
fn stretch_selecting_precise(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("coordinate fields are not yet displayed")]
fn coord_fields_not_displayed(_world: &mut BddWorld) {
    expect::not_implemented("coordinate fields are not yet displayed");
}

#[when("the standalone diagonal and its lower-left endpoint as base are selected")]
fn select_diag_and_lower_left_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the endpoint prompt, triad, X and Y toolbar and reset controls appear")]
fn endpoint_prompt_and_toolbar_appear(_world: &mut BddWorld) {
    expect::not_implemented(
        "the endpoint prompt, triad, X and Y toolbar and reset controls appear",
    );
}

#[when("X=5 and Y=0 are entered and Escape is pressed")]
fn enter_x5_y0_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the preview is discarded")]
fn preview_discarded(_world: &mut BddWorld) {
    expect::not_implemented("the preview is discarded");
}

#[given(
    "the user opens Stretch, enables Precise Input, disables optimization and cancels the command"
)]
fn open_precise_no_opt_cancel(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the standalone line starts at its lower location")]
fn standalone_line_lower(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Stretch reopens")]
fn stretch_reopens(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Precise Input is retained checked and optimization unchecked")]
fn precise_retained_opt_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("Precise Input is retained checked and optimization unchecked");
}

#[when(
    "the same line and its lower-left endpoint at the sketch origin are selected as geometry and base"
)]
fn select_same_line_origin_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("X=5 and Y=0 are entered and Return pressed")]
fn enter_x5_y0_return(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Stretch returns to geometry selection with the line displaced upward")]
fn stretch_returns_displaced(_world: &mut BddWorld) {
    expect::not_implemented("Stretch returns to geometry selection with the line displaced upward");
}

#[then("the accepted displacement remains")]
fn accepted_displacement_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted displacement remains");
}

#[when("Undo and immediate Redo are invoked")]
fn undo_and_immediate_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the lower and upper positions respectively return")]
fn lower_and_upper_return(_world: &mut BddWorld) {
    expect::not_implemented("the lower and upper positions respectively return");
}

#[given("Stretch is open with Precise Input and Optimize for Single Selection unchecked")]
fn stretch_open_both_unchecked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when(
    "the user drags a right-to-left crossing box around only the isolated line's right endpoint"
)]
fn drag_crossing_around_right_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the settled state is observed")]
fn settled_state_observed(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("no selected highlight appears")]
#[then("no selection highlight appears")]
fn no_selection_highlight(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
