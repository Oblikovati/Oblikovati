// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_g` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user selects the 3D Model ribbon tab")]
fn select_model(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_model");
}

#[given(
    "the Modify additional command area is pinned and remains open after a click in empty viewport space"
)]
fn pinned_before_home(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "pinned_before_home");
}

#[when("the user selects the Home document tab")]
fn select_home_document(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_home_document");
}

#[then("Home is displayed and the Modify additional command area is no longer visible")]
fn home_without_expansion(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "home_without_expansion");
}

#[when("the user returns to the part document tab")]
fn return_to_part(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "return_to_part");
}

#[then("the 3D Model ribbon is visible and the Modify additional command area is closed")]
fn model_without_expansion(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "model_without_expansion");
}

#[then("the Modify additional command area closes")]
fn modify_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "modify_closes");
}

#[given("the 3D Model Modify panel's unpinned additional command area is open")]
fn modify_unpinned(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "modify_unpinned");
}

#[when("the user clicks the Simplification panel expansion arrow")]
#[when("the user opens the Simplification additional command area")]
fn open_simplification(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_simplification");
}

#[then("the Simplification additional command area opens")]
fn simplification_opens(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "simplification_opens");
}

#[then("it displays \"Remove Details\", \"Fill Voids\", and \"Define Envelopes\"")]
fn simplification_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "simplification_commands");
}

#[then("the Simplification additional command area closes")]
fn simplification_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "simplification_closes");
}

#[then("the part and 3D Model ribbon remain visible")]
fn part_and_model(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "part_and_model");
}

#[then("both the Modify and Simplification additional command areas are visible")]
#[then("both additional command areas remain visible")]
fn both_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "both_visible");
}

#[then("the pinned Modify additional command area remains visible")]
fn modify_still_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "modify_still_visible");
}

#[when("the user opens and pins the Simplification additional command area")]
fn pin_simplification(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "pin_simplification");
}

#[when("the user unpins Simplification and clicks empty viewport space")]
fn unpin_simplification(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "unpin_simplification");
}

#[when("the user unpins Modify and clicks empty viewport space")]
fn unpin_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "unpin_modify");
}

#[given("a part containing an extrusion is active in the MCAD Software")]
fn extrusion_part(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "extrusion_part");
}

#[given("the full 3D Model ribbon has the Modify additional-command area open and unpinned")]
fn browser_unpinned(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "browser_unpinned");
}

#[given("the full 3D Model ribbon has the Modify additional-command area open and pinned")]
fn browser_pinned(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "browser_pinned");
}

#[when("the user selects the extrusion in the model browser")]
fn select_browser_extrusion(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "select_browser_extrusion");
}

#[then("the additional-command area closes")]
fn browser_expansion_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "browser_expansion_closed");
}

#[then("the additional-command area remains open")]
fn browser_expansion_open(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "browser_expansion_open");
}

#[then("the extrusion is selected in the browser")]
fn browser_extrusion_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "browser_extrusion_selected");
}

#[then("its geometry is highlighted in the viewport")]
fn browser_geometry_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "browser_geometry_highlighted");
}

#[when("the user unpins the additional-command area and clicks empty viewport space")]
fn unpin_browser_expansion(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "unpin_browser_expansion");
}

#[when("the user clicks the 3D Model tab")]
#[when("the user clicks the 3D Model tab again")]
#[when("the user clicks the selected 3D Model tab")]
fn click_model_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "click_model_tab");
}

#[when("the user clicks the selected 3D Model tab again")]
fn click_model_tab_again(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "click_model_tab_again");
}

#[then("the additional area shows Move Bodies, Bend Part and Copy Object")]
#[then("the area shows Move Bodies, Bend Part, and Copy Object")]
fn temporary_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_commands");
}

#[then("the additional area and the temporary command area close")]
#[then("both command areas close")]
fn temporary_and_additional_close(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_and_additional_close");
}

#[then("the Modify additional-command area remains closed")]
fn temporary_expansion_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_expansion_closed");
}

#[then("the temporary command area remains visible")]
fn temporary_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_remains");
}

#[then("the Modify additional-command area remains visible")]
fn temporary_expansion_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_expansion_visible");
}

#[then("the temporary command area closes")]
fn temporary_area_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_area_closed");
}

#[then("the Modify additional-command area closes")]
fn temporary_modify_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_modify_closes");
}

#[then("the temporary command area displays the Tools panels")]
fn temporary_tools(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_tools");
}

#[then("the temporary command area displays the 3D Model panels")]
fn temporary_model(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "temporary_model");
}

#[when("the user opens the Modify additional command area and pins it")]
#[when("the user opens and pins the Modify additional command area")]
#[when("the user opens and pins the Modify additional-command area")]
fn open_and_pin_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel", "open_and_pin_modify");
}

#[then("the ribbon context menu appears and the additional commands remain visible")]
fn title_menu_with_expansion(world: &mut BddWorld) {
    step_check(world, "ribbon_panel", "title_menu_with_expansion");
}
