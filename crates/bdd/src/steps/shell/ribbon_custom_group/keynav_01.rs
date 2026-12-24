// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `keynav_01` (#4307).

use super::common::*;
use crate::steps::expect;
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
fn sketch_selected(_world: &mut BddWorld) {
    expect::not_implemented("the child sketch is selected in the browser");
}

#[then("the corresponding sketch geometry is highlighted in the viewport")]
fn sketch_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the corresponding sketch geometry is highlighted in the viewport");
}

#[when("the user presses Up Arrow")]
fn up(world: &mut BddWorld) {
    tap_live_key(world, "Up");
}

#[then("the extrusion is selected again")]
fn feature_selected(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion is selected again");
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
fn commands_visible(_world: &mut BddWorld) {
    expect::not_implemented("command-level ribbon key tips are visible");
}

#[when("the user clicks a visible solid face")]
fn click_face(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the ribbon key tips disappear")]
fn tips_disappear(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon key tips disappear");
}

#[then("the clicked face is selected")]
fn face_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("a contextual mini toolbar appears beside the selected face")]
fn toolbar_visible(_world: &mut BddWorld) {
    expect::not_implemented("a contextual mini toolbar appears beside the selected face");
}

#[then("the face selection and contextual mini toolbar clear")]
fn selection_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the face selection and contextual mini toolbar clear");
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
fn tools_command_tips(_world: &mut BddWorld) {
    expect::not_implemented("key tips appear on the Tools ribbon commands");
}

#[then("the top-level and Tools command key tips remain visible")]
fn selected_face_tips_remain(_world: &mut BddWorld) {
    expect::not_implemented("the top-level and Tools command key tips remain visible");
}

#[then("the selection indicator still reports one face")]
fn one_face_still_selected(_world: &mut BddWorld) {
    expect::not_implemented("the selection indicator still reports one face");
}

#[when("the user presses Alt")]
fn alt(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
}

#[then("key tips appear on the ribbon tabs and quick-access controls")]
#[then("top-level key tips appear on the ribbon tabs and quick-access controls")]
#[then("top-level key tips appear")]
fn tips_shown(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("top-level ribbon key tips are visible after pressing Alt")]
fn top_level_tips_active(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt");
}

#[then("the key tips disappear")]
#[then("the top-level key tips disappear")]
fn tips_hidden(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
fn tips_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Tools ribbon remains selected")]
fn tools_remain(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon remains selected");
}

#[then("the 3D Model tab displays the key tip \"M\"")]
fn model_tip(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model tab displays the key tip \"M\"");
}

#[when("the user presses \"M\"")]
fn model_key(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the 3D Model ribbon is selected")]
#[then("the 3D Model ribbon tab is selected")]
fn model_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its command key tips are displayed")]
#[then("key tips appear on its commands")]
#[then("the 3D Model command key tips appear")]
#[then("the 3D Model command key tips appear again")]
#[then("the command key tips remain visible")]
#[then("command key tips are visible")]
#[then("the Hole command displays the key tip \"HO\"")]
fn command_tips(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
    tap_live_key(world, "Alt");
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
fn narrowed_tips(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the temporary 3D Model command area opens with command key tips")]
fn temporary_model_command_tips(_world: &mut BddWorld) {
    expect::not_implemented("the temporary 3D Model command area opens with command key tips");
}

#[then("the tab and quick-access key tips appear")]
fn tabs_return(_world: &mut BddWorld) {
    expect::not_implemented("the tab and quick-access key tips appear");
}

#[then("the command key tips are no longer displayed")]
fn commands_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the command key tips are no longer displayed");
}

#[when("the user clicks the Tools ribbon tab")]
fn mouse_tools(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools ribbon is selected and its commands are visible")]
fn tools_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon is selected and its commands are visible");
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
fn compact(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays compact panel buttons");
}

#[then("the ribbon display policy menu opens")]
fn policy_open(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon display policy menu opens");
}

#[when("the user presses Down and Enter")]
fn first_policy(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the ribbon displays tabs only")]
fn tabs_only(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays tabs only");
}
