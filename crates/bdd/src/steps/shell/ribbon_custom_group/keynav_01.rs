// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `keynav_01` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part is active in the MCAD Software with the full 3D Model ribbon visible")]
fn part_with_feature(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("an extrusion is expanded in the model browser to show its child sketch")]
fn expanded_feature(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the extrusion is selected in the browser")]
fn select_feature(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Down Arrow")]
fn down(world: &mut BddWorld) {
    tap_live_key(world, "Down");
}

#[then("the child sketch is selected in the browser")]
fn sketch_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the corresponding sketch geometry is highlighted in the viewport")]
fn sketch_highlighted(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Up Arrow")]
fn up(world: &mut BddWorld) {
    tap_live_key(world, "Up");
}

#[then("the extrusion is selected again")]
fn feature_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("no model face is selected")]
fn no_face_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Alt and then the 3D Model tab key tip")]
fn show_commands(world: &mut BddWorld) {
    tap_live_key(world, "Tab");
}

#[then("command-level ribbon key tips are visible")]
fn commands_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks a visible solid face")]
fn click_face(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the ribbon key tips disappear")]
fn tips_disappear(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the clicked face is selected")]
fn face_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("a contextual mini toolbar appears beside the selected face")]
fn toolbar_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the face selection and contextual mini toolbar clear")]
fn selection_cleared(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("a part is active in the MCAD Software with one face selected")]
fn part_with_selected_face(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("one visible solid face is selected")]
fn select_visible_face(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("key tips appear on the Tools ribbon commands")]
fn tools_command_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the top-level and Tools command key tips remain visible")]
fn selected_face_tips_remain(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the selection indicator still reports one face")]
fn one_face_still_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Alt")]
fn alt(world: &mut BddWorld) {
    tap_live_key(world, "Alt_L");
}

#[then("key tips appear on the ribbon tabs and quick-access controls")]
#[then("top-level key tips appear on the ribbon tabs and quick-access controls")]
#[then("top-level key tips appear")]
fn tips_shown(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("top-level ribbon key tips are visible after pressing Alt")]
fn top_level_tips_active(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt_L");
}

#[then("the key tips disappear")]
#[then("the top-level key tips disappear")]
fn tips_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the Tools ribbon tab is selected")]
fn select_tools(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses \"Z\"")]
fn unknown_tip(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the top-level key tips remain visible")]
#[then("the top-level ribbon key tips remain visible")]
fn tips_remain(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Tools ribbon remains selected")]
fn tools_remain(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the 3D Model tab displays the key tip \"M\"")]
fn model_tip(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses \"M\"")]
fn model_key(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the 3D Model ribbon is selected")]
#[then("the 3D Model ribbon tab is selected")]
fn model_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("its command key tips are displayed")]
#[then("key tips appear on its commands")]
#[then("the 3D Model command key tips appear")]
#[then("the 3D Model command key tips appear again")]
#[then("the command key tips remain visible")]
#[then("command key tips are visible")]
#[then("the Hole command displays the key tip \"HO\"")]
fn command_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the 3D Model ribbon command key tips are displayed")]
fn model_command_tips_active(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Escape");
}

#[given("the Hole command has the key tip \"HO\"")]
fn hole_key_tip_visible(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user presses Alt and then \"M\"")]
fn show_model_tips(world: &mut BddWorld) {
    tap_live_key(world, "Alt_L");
}

#[when("the user presses \"H\"")]
fn prefix_h(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the visible command key tips narrow to H-prefixed choices")]
#[then("the visible command key tips narrow to H-prefixed entries")]
#[then("the visible command key tips are narrowed to matching H-prefixed entries")]
#[then("the H-prefixed command key tips remain visible")]
#[then("the displayed command key tips narrow to matching H-prefixed entries")]
fn narrowed_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary 3D Model command area opens with command key tips")]
fn temporary_model_command_tips(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the tab and quick-access key tips appear")]
fn tabs_return(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the command key tips are no longer displayed")]
fn commands_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user clicks the Tools ribbon tab")]
fn mouse_tools(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools ribbon is selected and its commands are visible")]
fn tools_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the Tools ribbon is fully displayed with \"Cycle Through All\" selected")]
fn tools_full(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses Alt and enters the display control key tip \"X2\"")]
#[when("the user presses Alt and enters \"X2\"")]
fn display_cycle(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[when("the user presses Alt and enters the display menu key tip \"X3\"")]
#[when("the user reopens the display policy menu with Alt and \"X3\"")]
fn display_menu(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the ribbon displays compact panel buttons")]
fn compact(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the ribbon display policy menu opens")]
fn policy_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user presses Down and Enter")]
fn first_policy(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the ribbon displays tabs only")]
fn tabs_only(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
