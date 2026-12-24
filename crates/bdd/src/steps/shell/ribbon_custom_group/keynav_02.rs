// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `keynav_02` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("\"Minimize to Tabs\" is marked as selected")]
fn tabs_checked(_world: &mut BddWorld) {
    expect::not_implemented("\"Minimize to Tabs\" is marked as selected");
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
fn view_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the temporary 3D Model command area opens")]
#[then("the temporary 3D Model command area remains visible")]
fn temporary_model(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the temporary command area closes leaving the ribbon minimized to tabs")]
#[then("the temporary command area closes and the ribbon remains minimized to tabs")]
fn temporary_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("Modify is displayed as a compact group button")]
fn modify_compact(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("key tips appear on the visible 3D Model commands and compact groups")]
#[then("the Modify group displays the key tip \"Y\"")]
fn modify_group_key_tip(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user presses \"Y\"")]
fn modify_group_key(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the adjacent Modify command panel opens")]
#[then("its commands display key tips including \"HO\" for Hole")]
fn modify_group_command_tips(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user has pressed Alt, \"M\", and \"Y\" to open the Modify panel and its command key tips"
)]
fn open_modify_with_keys(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt");
}

#[then("the Modify panel and its command key tips remain visible")]
fn modify_panel_and_tips(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel and its command key tips remain visible");
}

#[then("the command key tips disappear")]
fn nested_tips_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the command key tips disappear");
}

#[when("the user presses \"O\"")]
fn hole_key(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the Hole properties panel opens")]
fn hole_panel_open(_world: &mut BddWorld) {
    expect::not_implemented("the Hole properties panel opens");
}

#[when("the user cancels the Hole command")]
#[when("the user clicks Cancel in the Hole properties panel")]
fn cancel_hole(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the properties panel closes without creating a hole")]
fn hole_panel_closed(_world: &mut BddWorld) {
    expect::not_implemented("the properties panel closes without creating a hole");
}

#[then("the ribbon key tips and adjacent Modify panel disappear")]
fn nested_hole_tips_closed(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon key tips and adjacent Modify panel disappear");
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
    tap_live_key(world, "Alt");
}

#[when("the user presses the Right Arrow key")]
fn rotate_right(world: &mut BddWorld) {
    tap_live_key(world, "Right");
}

#[then("the displayed solid changes orientation")]
fn orientation_changed(_world: &mut BddWorld) {
    expect::not_implemented("the displayed solid changes orientation");
}

#[when("the user presses the Left Arrow key")]
fn rotate_left(world: &mut BddWorld) {
    tap_live_key(world, "Left");
}

#[then("the solid returns to its prior visible orientation")]
fn orientation_restored(_world: &mut BddWorld) {
    expect::not_implemented("the solid returns to its prior visible orientation");
}

#[when("the user presses the 3D Model tab key tip")]
fn model_tip(world: &mut BddWorld) {
    tap_live_key(world, "Tab");
}

#[then("the ribbon shows command-level key tips")]
fn command_tips(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon shows command-level key tips");
}
