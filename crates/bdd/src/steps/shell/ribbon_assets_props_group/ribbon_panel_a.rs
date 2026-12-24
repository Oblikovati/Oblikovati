// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_a` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part has no visible unadaptive sketch suitable for Bend Part")]
fn no_visible_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks Bend Part outside that menu")]
fn click_bend(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the context menu closes and a notice says a visible unadaptive sketch is needed")]
fn prerequisite_notice(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context menu closes and a notice says a visible unadaptive sketch is needed",
    );
}

#[then("the Modify additional command area remains visible behind the notice")]
fn expansion_behind_notice(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional command area remains visible behind the notice");
}

#[when("the user acknowledges the notice")]
fn acknowledge(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the notice closes and the Modify additional command area closes")]
fn notice_and_expansion_close(_world: &mut BddWorld) {
    expect::not_implemented("the notice closes and the Modify additional command area closes");
}

#[then("no bend feature has been created")]
fn no_bend_feature(_world: &mut BddWorld) {
    expect::not_implemented("no bend feature has been created");
}

#[given("the full Tools ribbon shows an unavailable Copy command in the Clipboard main panel")]
fn clipboard_main(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks that icon")]
fn right_click_main_icon(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user selects Move to Expanded Panel")]
fn move_to_expanded(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user opens the User Commands expansion")]
#[when("the user opens the User Commands expanded area")]
fn open_user_expansion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user right-clicks the expanded icon")]
fn right_click_expanded_icon(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user selects Move to Main Panel")]
fn move_to_main(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given("the full 3D Model ribbon is displayed with the Modify area closed")]
fn full_model_without_expansion(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
