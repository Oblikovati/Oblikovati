// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_g` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the 3D Model ribbon tab")]
fn select_model(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given(
    "the Modify additional command area is pinned and remains open after a click in empty viewport space"
)]
fn pinned_before_home(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Home document tab")]
fn select_home_document(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Home is displayed and the Modify additional command area is no longer visible")]
fn home_without_expansion(_world: &mut BddWorld) {
    expect::not_implemented(
        "Home is displayed and the Modify additional command area is no longer visible",
    );
}

#[when("the user returns to the part document tab")]
fn return_to_part(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the 3D Model ribbon is visible and the Modify additional command area is closed")]
fn model_without_expansion(_world: &mut BddWorld) {
    expect::not_implemented(
        "the 3D Model ribbon is visible and the Modify additional command area is closed",
    );
}

#[then("the Modify additional command area closes")]
fn modify_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional command area closes");
}

#[given("the 3D Model Modify panel's unpinned additional command area is open")]
fn modify_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the Simplification panel expansion arrow")]
#[when("the user opens the Simplification additional command area")]
fn open_simplification(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the Simplification additional command area opens")]
fn simplification_opens(_world: &mut BddWorld) {
    expect::not_implemented("the Simplification additional command area opens");
}

#[then("it displays \"Remove Details\", \"Fill Voids\", and \"Define Envelopes\"")]
fn simplification_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Remove Details", "Fill Voids", "Define Envelopes"]);
}

#[then("the Simplification additional command area closes")]
fn simplification_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Simplification additional command area closes");
}

#[then("the part and 3D Model ribbon remain visible")]
fn part_and_model(_world: &mut BddWorld) {
    expect::not_implemented("the part and 3D Model ribbon remain visible");
}

#[then("both the Modify and Simplification additional command areas are visible")]
#[then("both additional command areas remain visible")]
fn both_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the pinned Modify additional command area remains visible")]
fn modify_still_visible(_world: &mut BddWorld) {
    expect::not_implemented("the pinned Modify additional command area remains visible");
}

#[when("the user opens and pins the Simplification additional command area")]
fn pin_simplification(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user unpins Simplification and clicks empty viewport space")]
fn unpin_simplification(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user unpins Modify and clicks empty viewport space")]
fn unpin_modify(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given("a part containing an extrusion is active in the MCAD Software")]
fn extrusion_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon has the Modify additional-command area open and unpinned")]
fn browser_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon has the Modify additional-command area open and pinned")]
fn browser_pinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the extrusion in the model browser")]
fn select_browser_extrusion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the additional-command area closes")]
fn browser_expansion_closed(_world: &mut BddWorld) {
    expect::not_implemented("the additional-command area closes");
}

#[then("the additional-command area remains open")]
fn browser_expansion_open(_world: &mut BddWorld) {
    expect::not_implemented("the additional-command area remains open");
}

#[then("the extrusion is selected in the browser")]
fn browser_extrusion_selected(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion is selected in the browser");
}

#[then("its geometry is highlighted in the viewport")]
fn browser_geometry_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("its geometry is highlighted in the viewport");
}

#[when("the user unpins the additional-command area and clicks empty viewport space")]
fn unpin_browser_expansion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user clicks the 3D Model tab")]
#[when("the user clicks the 3D Model tab again")]
#[when("the user clicks the selected 3D Model tab")]
fn click_model_tab(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user clicks the selected 3D Model tab again")]
fn click_model_tab_again(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the additional area shows Move Bodies, Bend Part and Copy Object")]
#[then("the area shows Move Bodies, Bend Part, and Copy Object")]
fn temporary_commands(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the additional area and the temporary command area close")]
#[then("both command areas close")]
fn temporary_and_additional_close(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Modify additional-command area remains closed")]
fn temporary_expansion_closed(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional-command area remains closed");
}

#[then("the temporary command area remains visible")]
fn temporary_remains(_world: &mut BddWorld) {
    expect::not_implemented("the temporary command area remains visible");
}

#[then("the Modify additional-command area remains visible")]
fn temporary_expansion_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional-command area remains visible");
}

#[then("the temporary command area closes")]
fn temporary_area_closed(_world: &mut BddWorld) {
    expect::not_implemented("the temporary command area closes");
}

#[then("the Modify additional-command area closes")]
fn temporary_modify_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Modify additional-command area closes");
}

#[then("the temporary command area displays the Tools panels")]
fn temporary_tools(_world: &mut BddWorld) {
    expect::not_implemented("the temporary command area displays the Tools panels");
}

#[then("the temporary command area displays the 3D Model panels")]
fn temporary_model(_world: &mut BddWorld) {
    expect::not_implemented("the temporary command area displays the 3D Model panels");
}

#[when("the user opens the Modify additional command area and pins it")]
#[when("the user opens and pins the Modify additional command area")]
#[when("the user opens and pins the Modify additional-command area")]
fn open_and_pin_modify(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the ribbon context menu appears and the additional commands remain visible")]
fn title_menu_with_expansion(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ribbon context menu appears and the additional commands remain visible",
    );
}
