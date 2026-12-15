// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_c` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the part remains visible without applying the preview")]
#[then("the dialog closes without applying the move")]
fn motion_cancelled(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "motion_cancelled");
}

#[when("the user selects \"Move Bodies\" from the additional command area")]
fn select_move_body(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_move_body");
}

#[when("the user cancels the Move Bodies dialog")]
fn cancel_motion(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "cancel_motion");
}

#[then("the 3D Model ribbon displays command key tips")]
fn model_tips(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "model_tips");
}

#[then("the additional command area and its key tips remain visible")]
fn expansion_tips_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_tips_remain");
}

#[then("the additional command area and key tips close")]
fn expansion_tips_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "expansion_tips_closed");
}

#[given("\"Shell\" appears in the main area of the 3D Model \"Modify\" panel")]
#[given("Shell is in the Modify main panel")]
#[given("the full 3D Model ribbon shows Shell in the Modify main panel")]
#[then("\"Shell\" appears again in the main area of the \"Modify\" panel")]
#[then("Shell appears in the main Modify panel")]
fn shell_in_main(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "shell_in_main");
    step_check(world, "ribbon_panel", "shell_in_main");
}

#[when("the user right-clicks \"Shell\" and selects \"Move to Expanded Panel\"")]
#[when("the user moves Shell to the expanded panel using its context menu")]
fn move_shell_to_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "move_shell_to_expanded");
}

#[then("\"Shell\" is no longer visible in the main area")]
#[then("Shell is absent from the Modify main panel")]
fn shell_not_in_main(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "shell_not_in_main");
}

#[when("the user opens the \"Modify\" panel expansion")]
#[when("the user opens the Modify expanded panel")]
fn open_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_modify");
}

#[then("\"Shell\" appears in the expanded area")]
#[then("Shell is available in the expanded panel")]
fn shell_in_expanded(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "shell_in_expanded");
}

#[when("the user selects Shell from the expanded panel")]
fn launch_expanded_shell(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "launch_expanded_shell");
}

#[when("the user right-clicks \"Shell\" in the expanded area")]
fn right_click_shell_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "right_click_shell_expanded");
}

#[when("the user moves Shell back to the main panel using its context menu")]
fn restore_shell_from_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "restore_shell_from_expanded");
}

#[when("the user selects Tools and then returns to 3D Model")]
fn switch_tabs(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "switch_tabs");
}

#[given("a part is active in the MCAD Software outside sketch edit")]
fn active_part(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "active_part");
}

#[given("the full Sketch ribbon is selected")]
fn sketch_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "sketch_tab");
}

#[given("the Constrain additional-command area is closed")]
fn constrain_closed(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "constrain_closed");
}

#[when("the user opens the Constrain additional-command area")]
fn open_constrain(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_constrain");
}

#[then("the additional area appears below the Sketch ribbon")]
fn area_below_ribbon(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "area_below_ribbon");
}

#[then("its visible commands are unavailable outside sketch edit")]
fn commands_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "commands_unavailable");
}

#[then("the Sketch additional area closes")]
fn area_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "area_closes");
}

#[then("the 3D Model ribbon is visible")]
fn model_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "model_visible");
}

#[when("the user returns to the Sketch ribbon tab")]
fn return_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "return_sketch");
}

#[then("the Sketch ribbon is visible with its Constrain additional area closed")]
fn sketch_area_stays_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_area_stays_closed");
}

#[given("a part contains an existing editable sketch")]
fn part_with_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "part_with_sketch");
}

#[given("the full Sketch ribbon is visible outside sketch edit")]
fn sketch_visible_outside_edit(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "sketch_visible_outside_edit");
}

#[then("sketch commands become available and the Exit group shows Finish")]
fn sketch_commands_available(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_commands_available");
}

#[then("Edit Coordinate System and Constraint Inference Scope are visible")]
fn constrain_commands_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "constrain_commands_visible");
}

#[then("sketch edit ends and the part view returns")]
fn returns_to_part(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "returns_to_part");
}

#[then("the Constrain additional-command area closes")]
fn constrain_area_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "constrain_area_closes");
}

#[then("the original part geometry remains visible")]
fn original_part_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "original_part_visible");
}

#[given("a part containing an existing sketch is active in the MCAD Software")]
fn existing_sketch_part(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "existing_sketch_part");
}

#[given("the full Sketch ribbon is selected outside sketch edit")]
fn select_sketch_outside_edit(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_sketch_outside_edit");
}

#[given("the Create additional-command area is closed")]
fn create_closed(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "create_closed");
}

#[when("the user opens the Create additional-command area")]
fn open_create(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_create");
}

#[then("Create Block and Precise Input are visible but unavailable")]
fn create_commands_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "create_commands_unavailable");
}

#[then("no sketch edit is active")]
fn sketch_edit_inactive(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "sketch_edit_inactive");
}

#[given("a part has an active editable sketch in the MCAD Software")]
#[given("a part contains an active editable sketch in the MCAD Software")]
fn active_editable_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "active_editable_sketch");
}
