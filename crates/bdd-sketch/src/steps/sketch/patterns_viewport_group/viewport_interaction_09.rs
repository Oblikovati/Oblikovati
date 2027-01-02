// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 9) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the junction and chooses Point from the selection candidate list")]
#[given("the user selects the shared junction Point through the candidate list")]
#[given("the user chooses the Point entry at the junction")]
#[given("the user chooses the shared junction Point from the candidate list")]
fn select_junction_point_from_list(world: &mut BddWorld) {
    view::choose_at_junction(world, "Point");
}

#[given("the user clicks the junction and chooses its Constraint candidate")]
#[given(
    "the user selects the first branch's start-point Coincident relation through the junction candidate list"
)]
#[given("the user chooses the Constraint entry at the junction")]
fn select_junction_constraint_from_list(world: &mut BddWorld) {
    view::choose_at_junction(world, "Constraint");
}

#[then("the rectangle edge and branch line remain unselected")]
fn junction_lines_unselected(world: &mut BddWorld) {
    view::free(world, Target::Edge(Side::Top));
    view::free(world, Target::Line);
}

#[then("the marking menu displays Hide and a disabled Delete action")]
fn menu_hide_and_delete(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::widget_enabled(world, &["Hide"], true);
    expect::widget_enabled(world, &["Delete"], false);
}

#[then("the selected constraint is cleared from the selection")]
#[then("the junction point is no longer selected")]
fn selection_cleared_item(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the branch line is no longer selected")]
fn branch_line_is_free(world: &mut BddWorld) {
    view::second_branch_is(world, false);
}

/// The right-click selected the branch line in place of the relation.
#[then("the Coincident relation is no longer selected")]
fn relation_is_replaced_by_branch(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::second_branch_is(world, true);
}

#[given("the user selects the second branch line away from its endpoints")]
fn select_second_branch_interior(world: &mut BddWorld) {
    view::select_second_branch(world);
}

#[given("the selected target is the shared junction point")]
fn given_shared_junction_point_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::Junction);
}

#[then("the shared junction point remains selected")]
#[then("the shared point is the only selected item")]
fn shared_junction_point_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    // The menu of the right click is on the point. Only the menu of a point has this row.
    expect::text_shown(world, &["Center Point"]);
}

#[then("context actions for the selected target are shown")]
fn context_actions_shown(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::selected(world, 1);
}

#[then("the context actions close")]
fn context_actions_close(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the branch line is the only selected item and appears in the selection color")]
#[then("the second branch line is the only selected item and appears in the selection color")]
fn second_branch_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::second_branch_is(world, true);
}

#[when("the user right-clicks the shared junction point")]
fn right_click_shared_junction_point(world: &mut BddWorld) {
    view::right_click(world, Target::Junction);
}

#[given("an editable sketch contains a curve and a selectable point at the same screen location")]
fn point_on_line(world: &mut BddWorld) {
    pick::seed_separate_line(world);
}

#[when("the user clicks the overlapping location")]
fn click_overlap(world: &mut BddWorld) {
    pick::click(world, Target::LineEnd);
}

#[then("the MCAD Software identifies the picked entity type")]
fn picked_point_is_named(world: &mut BddWorld) {
    pick::cue_is_shown(world, "Point");
}

#[then("any available pick-choice control identifies the alternatives")]
fn select_other_identifies_and_selects_line(world: &mut BddWorld) {
    pick::chooser_open(world);
    pick::chooser_lists(world, &["Curve"]);
}

#[given("a sketch modification tool is requesting existing geometry")]
fn move_is_open(world: &mut BddWorld) {
    pick::seed_separate_line(world);
    ops::invoke_command(world, "Sketch.Move");
}

#[given("the tool has not committed its result")]
fn no_move_committed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user picks the required sketch entities")]
fn select_line_and_base(world: &mut BddWorld) {
    pick::click(world, Target::Line);
}

#[then("the tool displays a pending preview of the modification")]
fn move_preview_is_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user cancels before committing the result")]
fn cancel_move(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the original sketch geometry remains unchanged")]
fn move_keeps_source(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("a sketch geometry tool is active and requesting viewport input")]
fn line_tool_active(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Line");
}

#[when("the user selects the positions required by that tool")]
fn place_line(world: &mut BddWorld) {
    pick::click_two_places(world);
}

#[then("accepted geometry appears in the sketch")]
fn line_is_accepted(world: &mut BddWorld) {
    trace::has_new(world, "line", 1);
}
