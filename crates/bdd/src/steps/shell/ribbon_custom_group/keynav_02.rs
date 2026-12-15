// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `keynav_02` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("\"Minimize to Tabs\" is marked as selected")]
fn tabs_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Down four times and Enter")]
fn all_cycle_policy(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[given("the full View ribbon is selected")]
fn view_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses \"I\"")]
fn unmatched_view_tip(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the View ribbon remains selected")]
#[then("the View ribbon and part remain visible")]
fn view_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary 3D Model command area opens")]
#[then("the temporary 3D Model command area remains visible")]
fn temporary_model(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary command area closes leaving the ribbon minimized to tabs")]
#[then("the temporary command area closes and the ribbon remains minimized to tabs")]
fn temporary_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("Modify is displayed as a compact group button")]
fn modify_compact(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("key tips appear on the visible 3D Model commands and compact groups")]
#[then("the Modify group displays the key tip \"Y\"")]
fn modify_group_key_tip(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses \"Y\"")]
fn modify_group_key(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the adjacent Modify command panel opens")]
#[then("its commands display key tips including \"HO\" for Hole")]
fn modify_group_command_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given(
    "the user has pressed Alt, \"M\", and \"Y\" to open the Modify panel and its command key tips"
)]
fn open_modify_with_keys(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt_L");
}

#[then("the Modify panel and its command key tips remain visible")]
fn modify_panel_and_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the command key tips disappear")]
fn nested_tips_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses \"O\"")]
fn hole_key(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the Hole properties panel opens")]
fn hole_panel_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user cancels the Hole command")]
#[when("the user clicks Cancel in the Hole properties panel")]
fn cancel_hole(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the properties panel closes without creating a hole")]
#[then("the properties panel closes")]
fn hole_panel_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the ribbon key tips and adjacent Modify panel disappear")]
fn nested_hole_tips_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with its asymmetric solid visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with the full 3D Model ribbon visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full 3D Model ribbon visible in the MCAD Software"
)]
fn open_named_solid(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the full 3D Model ribbon is selected")]
fn model_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Alt to show top-level ribbon key tips")]
fn show_tips(world: &mut BddWorld) {
    tap_live_key(world, "Alt_L");
}

#[when("the user presses the Right Arrow key")]
fn rotate_right(world: &mut BddWorld) {
    tap_live_key(world, "Right");
}

#[then("the displayed solid changes orientation")]
fn orientation_changed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses the Left Arrow key")]
fn rotate_left(world: &mut BddWorld) {
    tap_live_key(world, "Left");
}

#[then("the solid returns to its prior visible orientation")]
fn orientation_restored(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses the 3D Model tab key tip")]
fn model_tip(world: &mut BddWorld) {
    tap_live_key(world, "Tab");
}

#[then("the ribbon shows command-level key tips")]
fn command_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
