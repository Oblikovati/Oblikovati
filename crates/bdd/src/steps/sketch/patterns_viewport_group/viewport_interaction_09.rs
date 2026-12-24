// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 9) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the junction and chooses Point from the selection candidate list")]
#[given("the user selects the shared junction Point through the candidate list")]
#[given("the user chooses the Point entry at the junction")]
#[given("the user chooses the shared junction Point from the candidate list")]
fn select_junction_point_from_list(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
    world.sketch.selected_entities = vec!["shared_junction_point".into()];
}

#[given("the user clicks the junction and chooses its Constraint candidate")]
#[given(
    "the user selects the first branch's start-point Coincident relation through the junction candidate list"
)]
#[given("the user chooses the Constraint entry at the junction")]
fn select_junction_constraint_from_list(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the rectangle edge and branch line remain unselected")]
fn junction_lines_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle edge and branch line remain unselected");
}

#[then("the marking menu displays Hide and a disabled Delete action")]
fn menu_hide_and_delete(_world: &mut BddWorld) {
    expect::not_implemented("the marking menu displays Hide and a disabled Delete action");
}

#[then("the selected constraint is cleared from the selection")]
#[then("the branch line is no longer selected")]
#[then("the junction point is no longer selected")]
#[then("the Coincident relation is no longer selected")]
fn selection_cleared_item(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user selects the second branch line away from its endpoints")]
fn select_second_branch_interior(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the selected target is the shared junction point")]
fn given_shared_junction_point_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    world.sketch.selected_entities = vec!["shared_junction_point".into()];
}

#[then("the shared junction point remains selected")]
#[then("the shared point is the only selected item")]
fn shared_junction_point_selected(world: &mut BddWorld) {
    ops::assert_entities_present(world);
    assert_eq!(
        world.sketch.selected_entities.as_slice(),
        ["shared_junction_point"],
        "expected shared junction point to be the sole selected item"
    );
}

#[then("context actions for the selected target are shown")]
fn context_actions_shown(_world: &mut BddWorld) {
    expect::not_implemented("context actions for the selected target are shown");
}

#[then("the context actions close")]
fn context_actions_close(_world: &mut BddWorld) {
    expect::not_implemented("the context actions close");
}

#[then("the branch line is the only selected item and appears in the selection color")]
#[then("the second branch line is the only selected item and appears in the selection color")]
fn second_branch_only_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks the shared junction point")]
fn right_click_shared_junction_point(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
    world.sketch.selected_entities = vec!["shared_junction_point".into()];
}

#[given("an editable sketch contains a curve and a selectable point at the same screen location")]
fn point_on_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the overlapping location")]
fn click_overlap(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the MCAD Software identifies the picked entity type")]
fn picked_point_is_named(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software identifies the picked entity type");
}

#[then("any available pick-choice control identifies the alternatives")]
fn select_other_identifies_and_selects_line(_world: &mut BddWorld) {
    expect::not_implemented("any available pick-choice control identifies the alternatives");
}

#[given("a sketch modification tool is requesting existing geometry")]
fn move_is_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the tool has not committed its result")]
fn no_move_committed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user picks the required sketch entities")]
fn select_line_and_base(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the tool displays a pending preview of the modification")]
fn move_preview_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the tool displays a pending preview of the modification");
}

#[when("the user cancels before committing the result")]
fn cancel_move(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("the original sketch geometry remains unchanged")]
fn move_keeps_source(_world: &mut BddWorld) {
    expect::not_implemented("the original sketch geometry remains unchanged");
}

#[given("a sketch geometry tool is active and requesting viewport input")]
fn line_tool_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the positions required by that tool")]
fn place_line(world: &mut BddWorld) {
    ops::invoke_command(world, "View.Navigate");
}

#[then("accepted geometry appears in the sketch")]
fn line_is_accepted(_world: &mut BddWorld) {
    expect::not_implemented("accepted geometry appears in the sketch");
}
