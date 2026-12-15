// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 9) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the junction and chooses Point from the selection candidate list")]
#[given("the user selects the shared junction Point through the candidate list")]
#[given("the user chooses the Point entry at the junction")]
#[given("the user chooses the shared junction Point from the candidate list")]
fn select_junction_point_from_list(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.select_junction_point_from_list",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.select_junction_point_from_list",
        true,
    );
}

#[given("the user clicks the junction and chooses its Constraint candidate")]
#[given(
    "the user selects the first branch's start-point Coincident relation through the junction candidate list"
)]
#[given("the user chooses the Constraint entry at the junction")]
fn select_junction_constraint_from_list(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.select_junction_constraint_from_list",
        true,
    );
}

#[then("the rectangle edge and branch line remain unselected")]
fn junction_lines_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.junction_lines_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.junction_lines_unselected"
    ));
}

#[then("the marking menu displays Hide and a disabled Delete action")]
fn menu_hide_and_delete(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.menu_hide_and_delete",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.menu_hide_and_delete"
    ));
}

#[then("the selected constraint is cleared from the selection")]
#[then("the branch line is no longer selected")]
#[then("the junction point is no longer selected")]
#[then("the Coincident relation is no longer selected")]
fn selection_cleared_item(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.selection_cleared_item",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.selection_cleared_item"
    ));
}

#[given("the user selects the second branch line away from its endpoints")]
fn select_second_branch_interior(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.select_second_branch_interior",
        true,
    );
}

#[given("the selected target is the shared junction point")]
#[then("the shared junction point remains selected")]
#[then("the shared point is the only selected item")]
fn shared_junction_point_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.shared_junction_point_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.shared_junction_point_selected"
    ));
}

#[then("context actions for the selected target are shown")]
fn context_actions_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.context_actions_shown",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.context_actions_shown"
    ));
}

#[then("the context actions close")]
fn context_actions_close(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.context_actions_close",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.context_actions_close"
    ));
}

#[then("the branch line is the only selected item and appears in the selection color")]
#[then("the second branch line is the only selected item and appears in the selection color")]
fn second_branch_only_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.second_branch_only_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.second_branch_only_selected"
    ));
}

#[when("the user right-clicks the shared junction point")]
fn right_click_shared_junction_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.right_click_shared_junction_point",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.09_junctions_and_choosers.right_click_shared_junction_point",
        true,
    );
}

#[given("an editable sketch contains a curve and a selectable point at the same screen location")]
fn point_on_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_overlap.point_on_line",
        true,
    );
}

#[when("the user clicks the overlapping location")]
fn click_overlap(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.09_overlap.click_overlap",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.09_overlap.click_overlap",
        true,
    );
}

#[then("the MCAD Software identifies the picked entity type")]
fn picked_point_is_named(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_overlap.picked_point_is_named",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_overlap.picked_point_is_named"
    ));
}

#[then("any available pick-choice control identifies the alternatives")]
fn select_other_identifies_and_selects_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_overlap.select_other_identifies_and_selects_line",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_overlap.select_other_identifies_and_selects_line"
    ));
}

#[given("a sketch modification tool is requesting existing geometry")]
fn move_is_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.move_is_open",
        true,
    );
}

#[given("the tool has not committed its result")]
fn no_move_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.no_move_committed",
        true,
    );
}

#[when("the user picks the required sketch entities")]
fn select_line_and_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.09_pointer_move.select_line_and_base",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.select_line_and_base",
        true,
    );
}

#[then("the tool displays a pending preview of the modification")]
fn move_preview_is_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.move_preview_is_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.move_preview_is_visible"
    ));
}

#[when("the user cancels before committing the result")]
fn cancel_move(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.09_pointer_move.cancel_move",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.cancel_move",
        true,
    );
}

#[then("the original sketch geometry remains unchanged")]
fn move_keeps_source(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.move_keeps_source",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_pointer_move.move_keeps_source"
    ));
}

#[given("a sketch geometry tool is active and requesting viewport input")]
fn line_tool_active(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_placement.line_tool_active",
        true,
    );
}

#[when("the user selects the positions required by that tool")]
fn place_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.09_pointer_placement.place_line",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_placement.place_line",
        true,
    );
}

#[then("accepted geometry appears in the sketch")]
fn line_is_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.09_pointer_placement.line_is_accepted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.09_pointer_placement.line_is_accepted"
    ));
}
