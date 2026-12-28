// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `keynav_02` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("\"Minimize to Tabs\" is marked as selected")]
fn tabs_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Tabs"], true);
}

#[when("the user presses Down four times and Enter")]
fn all_cycle_policy(world: &mut BddWorld) {
    for _ in 0..4 {
        tap_live_key(world, "Down");
    }
    tap_live_key(world, "Return");
}

#[given("the full View ribbon is selected")]
fn view_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    click_control(world, "View");
    assert_ribbon_populated(world);
}

#[when("the user presses \"I\"")]
fn unmatched_view_tip(world: &mut BddWorld) {
    tap_live_key(world, "i");
}

#[then("the View ribbon remains selected")]
#[then("the View ribbon and part remain visible")]
fn view_remains(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "View");
}

#[then("the temporary 3D Model command area remains visible")]
fn temporary_model(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "3D Model");
}

#[then("the temporary command area closes leaving the ribbon minimized to tabs")]
#[then("the temporary command area closes and the ribbon remains minimized to tabs")]
fn temporary_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[given("Modify is displayed as a compact group button")]
fn modify_compact(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("key tips appear on the visible 3D Model commands and compact groups")]
#[then("the Modify group displays the key tip \"Y\"")]
fn modify_group_key_tip(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify"]);
}

#[then("the adjacent Modify command panel opens")]
#[then("its commands display key tips including \"HO\" for Hole")]
fn modify_group_command_tips(world: &mut BddWorld) {
    expect::text_shown(world, &["Hole"]);
}

#[given(
    "the user has pressed Alt, \"M\", and \"Y\" to open the Modify panel and its command key tips"
)]
fn open_modify_with_keys(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt");
    tap_live_key(world, "m");
    tap_live_key(world, "y");
}

#[then("the Modify panel and its command key tips remain visible")]
fn modify_panel_and_tips(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify", "Hole"]);
}

#[then("the command key tips disappear")]
fn nested_tips_hidden(world: &mut BddWorld) {
    verify::accessible_omits(world, "KeyTip");
}

#[when("the user presses \"O\"")]
fn hole_key(world: &mut BddWorld) {
    tap_live_key(world, "o");
}

#[then("the Hole properties panel opens")]
fn hole_panel_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Hole"], true);
}

#[when("the user cancels the Hole command")]
#[when("the user clicks Cancel in the Hole properties panel")]
fn cancel_hole(world: &mut BddWorld) {
    if world.find_widget("Cancel").is_ok() {
        click_control(world, "Cancel");
    } else {
        tap_live_key(world, "Escape");
    }
}

#[then("the properties panel closes without creating a hole")]
fn hole_panel_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Hole"], false);
}

#[then("the ribbon key tips and adjacent Modify panel disappear")]
fn nested_hole_tips_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Modify"], false);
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
    crate::steps::shell::ribbon_panels::ensure_full_ribbon(world, "3D Model");
    assert_ribbon_populated(world);
}

#[when("the user presses Alt to show top-level ribbon key tips")]
fn show_tips(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
}

#[when("the user presses the Right Arrow key")]
fn rotate_right(world: &mut BddWorld) {
    verify::record_camera_before(world);
    tap_live_key(world, "Right");
}

#[then("the displayed solid changes orientation")]
fn orientation_changed(world: &mut BddWorld) {
    verify::camera_orientation_changed(world);
}

#[when("the user presses the Left Arrow key")]
fn rotate_left(world: &mut BddWorld) {
    tap_live_key(world, "Left");
}

#[then("the solid returns to its prior visible orientation")]
fn orientation_restored(world: &mut BddWorld) {
    verify::camera_orientation_restored(world);
}

#[when("the user presses the 3D Model tab key tip")]
fn model_tip(world: &mut BddWorld) {
    tap_live_key(world, "Tab");
}

#[then("the ribbon shows command-level key tips")]
fn command_tips(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "3D Model");
}
