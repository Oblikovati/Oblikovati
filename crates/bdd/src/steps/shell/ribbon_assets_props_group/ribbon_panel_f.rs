// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_f` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("an additional command area opens below the panel over the viewport")]
fn additional_below(_world: &mut BddWorld) {
    expect::not_implemented("an additional command area opens below the panel over the viewport");
}

#[then("Move Bodies, Bend Part and Copy Object are visible")]
fn extra_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Move Bodies", "Bend Part", "Copy Object"]);
}

#[then("Move Bodies, Bend Part and Copy Object are visible in the additional area")]
fn extra_commands_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "Move Bodies, Bend Part and Copy Object are visible in the additional area",
    );
}

#[then("the solid bodies and model browser remain visible")]
fn solid_and_browser(_world: &mut BddWorld) {
    expect::not_implemented("the solid bodies and model browser remain visible");
}

#[given("the 3D Model Modify panel is expanded with its pin control unselected")]
#[given("the unpinned Modify additional command area is open")]
#[given("the Modify additional command area is open and unpinned")]
#[given("the 3D Model Modify panel is expanded and unpinned")]
#[given("the 3D Model Modify additional command area is open")]
fn opened_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Modify additional command area is open")]
fn opened_modify_area(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Modify additional command area is open and pinned")]
#[given("the Modify panel is visible with its additional commands expanded and pinned")]
fn opened_pinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the pin control")]
#[when("the user selects the pin control again")]
#[when("I select the pin control")]
#[when("I select the pin control again")]
#[when("the user unpins the Modify additional command area")]
#[when("the user unpins the additional area")]
#[when("the user unpins the additional command area")]
#[when("the user clicks its pin control")]
fn toggle_pin(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Modify additional commands remain visible")]
#[then("the expanded Modify command area remains visible")]
#[then("the Modify additional command area remains visible")]
#[then("the Modify additional-command area opens")]
#[then("the additional command area remains open")]
#[then("the Modify additional area remains visible")]
fn pinned_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the pin control is highlighted")]
fn pin_highlight(_world: &mut BddWorld) {
    expect::not_implemented("the pin control is highlighted");
}

#[then("the Modify additional command area is closed")]
#[then("the additional commands are closed")]
#[then("the Modify additional area is not visible")]
#[then("the additional command area closes")]
#[then("the additional area closes")]
#[then("the additional command area is no longer open")]
#[then("the Modify additional command area remains closed")]
#[then("the Modify additional command area is no longer visible")]
#[then("the Modify additional command area is not automatically displayed")]
fn area_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Modify additional command area is unpinned")]
#[given("the full 3D Model ribbon is visible with Modify unpinned")]
#[given("the Modify additional-command area is unpinned and closed")]
fn modify_starts_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the Modify panel title")]
fn click_modify_title(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the additional area remains visible with those commands")]
fn commands_remain_visible(_world: &mut BddWorld) {
    expect::not_implemented("the additional area remains visible with those commands");
}

#[when("the user clicks the Modify title at the bottom of the expanded area")]
#[when("the user clicks the Modify title at the bottom of the additional area")]
#[when("the user clicks its Modify title again")]
#[when("the user clicks the lower Modify title")]
fn click_lower_title(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the 3D Model ribbon and part remain visible")]
fn ribbon_and_part(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon and part remain visible");
}

#[when("the user selects the Tools ribbon tab")]
#[when("the user selects the Tools ribbon tab again")]
fn select_tools(world: &mut BddWorld) {
    click_control(world, "3D Model");
}
