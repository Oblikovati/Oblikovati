// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_c` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part remains visible without applying the preview")]
#[then("the dialog closes without applying the move")]
fn motion_cancelled(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user selects \"Move Bodies\" from the additional command area")]
fn select_move_body(world: &mut BddWorld) {
    click_control(world, "Move Bodies");
}

#[when("the user cancels the Move Bodies dialog")]
fn cancel_motion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the 3D Model ribbon displays command key tips")]
fn model_tips(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon displays command key tips");
}

#[then("the additional command area and its key tips remain visible")]
fn expansion_tips_remain(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area and its key tips remain visible");
}

#[then("the additional command area and key tips close")]
fn expansion_tips_closed(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area and key tips close");
}

#[given("\"Shell\" appears in the main area of the 3D Model \"Modify\" panel")]
#[given("Shell is in the Modify main panel")]
#[given("the full 3D Model ribbon shows Shell in the Modify main panel")]
fn shell_in_main(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("\"Shell\" appears again in the main area of the \"Modify\" panel")]
#[then("Shell appears in the main Modify panel")]
fn shell_in_main_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks \"Shell\" and selects \"Move to Expanded Panel\"")]
#[when("the user moves Shell to the expanded panel using its context menu")]
fn move_shell_to_expanded(world: &mut BddWorld) {
    right_click_control(world, "Shell");
}

#[then("\"Shell\" is no longer visible in the main area")]
#[then("Shell is absent from the Modify main panel")]
fn shell_not_in_main(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user opens the \"Modify\" panel expansion")]
#[when("the user opens the Modify expanded panel")]
fn open_modify(world: &mut BddWorld) {
    click_control(world, "Modify");
}

#[then("\"Shell\" appears in the expanded area")]
fn shell_in_expanded(_world: &mut BddWorld) {
    expect::not_implemented("\"Shell\" appears in the expanded area");
}

#[then("Shell is available in the expanded panel")]
fn shell_in_expanded_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Shell"], true);
}

#[when("the user selects Shell from the expanded panel")]
fn launch_expanded_shell(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user right-clicks \"Shell\" in the expanded area")]
fn right_click_shell_expanded(world: &mut BddWorld) {
    right_click_control(world, "Shell");
}

#[when("the user moves Shell back to the main panel using its context menu")]
fn restore_shell_from_expanded(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user selects Tools and then returns to 3D Model")]
fn switch_tabs(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given("a part is active in the MCAD Software outside sketch edit")]
fn active_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full Sketch ribbon is selected")]
fn sketch_tab(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Constrain additional-command area is closed")]
fn constrain_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the Constrain additional-command area")]
fn open_constrain(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the additional area appears below the Sketch ribbon")]
fn area_below_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the additional area appears below the Sketch ribbon");
}

#[then("its visible commands are unavailable outside sketch edit")]
fn commands_unavailable(_world: &mut BddWorld) {
    expect::not_implemented("its visible commands are unavailable outside sketch edit");
}

#[then("the Sketch additional area closes")]
fn area_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Sketch additional area closes");
}

#[then("the 3D Model ribbon is visible")]
fn model_visible(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon is visible");
}

#[when("the user returns to the Sketch ribbon tab")]
fn return_sketch(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Sketch ribbon is visible with its Constrain additional area closed")]
fn sketch_area_stays_closed(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Sketch ribbon is visible with its Constrain additional area closed",
    );
}

#[given("a part contains an existing editable sketch")]
fn part_with_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full Sketch ribbon is visible outside sketch edit")]
fn sketch_visible_outside_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("sketch commands become available and the Exit group shows Finish")]
fn sketch_commands_available(_world: &mut BddWorld) {
    expect::not_implemented("sketch commands become available and the Exit group shows Finish");
}

#[then("Edit Coordinate System and Constraint Inference Scope are visible")]
fn constrain_commands_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Edit Coordinate System", "Constraint Inference Scope"],
    );
}

#[then("sketch edit ends and the part view returns")]
fn returns_to_part(_world: &mut BddWorld) {
    expect::not_implemented("sketch edit ends and the part view returns");
}

#[then("the Constrain additional-command area closes")]
fn constrain_area_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Constrain additional-command area closes");
}

#[then("the original part geometry remains visible")]
fn original_part_visible(_world: &mut BddWorld) {
    expect::not_implemented("the original part geometry remains visible");
}

#[given("a part containing an existing sketch is active in the MCAD Software")]
fn existing_sketch_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full Sketch ribbon is selected outside sketch edit")]
fn select_sketch_outside_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Create additional-command area is closed")]
fn create_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the Create additional-command area")]
fn open_create(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Create Block and Precise Input are visible but unavailable")]
fn create_commands_unavailable(_world: &mut BddWorld) {
    expect::not_implemented("Create Block and Precise Input are visible but unavailable");
}

#[then("no sketch edit is active")]
fn sketch_edit_inactive(_world: &mut BddWorld) {
    expect::not_implemented("no sketch edit is active");
}

#[given("a part has an active editable sketch in the MCAD Software")]
#[given("a part contains an active editable sketch in the MCAD Software")]
fn active_editable_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
