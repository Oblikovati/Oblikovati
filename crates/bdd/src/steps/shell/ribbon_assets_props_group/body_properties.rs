// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `body_properties` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part containing one visible solid body is active in the MCAD Software")]
#[given("a part with a visible solid body is active in the MCAD Software")]
fn given_part(world: &mut BddWorld) {
    step_op(world, "body_properties", "given_part");
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open in the MCAD Software with `Solid1` visible"
)]
fn given_saved_part(world: &mut BddWorld) {
    step_op(world, "body_properties", "given_saved_part");
}

#[given("the body's physical properties are unavailable in the current session")]
#[given(
    "no physical-property update has been requested for `Solid1` since this document instance was opened"
)]
fn unavailable(world: &mut BddWorld) {
    step_op(world, "body_properties", "unavailable");
}

#[given("the body appearance is set to As Part")]
fn as_part(world: &mut BddWorld) {
    step_op(world, "body_properties", "as_part");
}

#[given("Body Properties is open for the body")]
fn given_open(world: &mut BddWorld) {
    step_op(world, "body_properties", "given_open");
}

#[when("I right-click the body in the model browser")]
fn right_click_body(world: &mut BddWorld) {
    step_op(world, "body_properties", "right_click_body");
}

#[when("I choose Properties")]
fn choose_properties(world: &mut BddWorld) {
    step_op(world, "body_properties", "choose_properties");
}

#[when("I choose Update")]
fn choose_update(world: &mut BddWorld) {
    step_op(world, "body_properties", "choose_update");
}

#[then("the solid remains highlighted in the viewport")]
fn highlighted_behind(world: &mut BddWorld) {
    step_check(world, "body_properties", "highlighted_behind");
}

#[when("I reopen Body Properties for the same body in the same session")]
#[when("I reopen Body Properties for the same body")]
#[when("I open Body Properties for the body from the model browser")]
#[when("the user reopens Body Properties for the same body")]
#[when("the user opens Body Properties for the body from the model browser")]
fn reopen(world: &mut BddWorld) {
    step_op(world, "body_properties", "reopen");
}

#[when("I open the Body Appearance list")]
#[when("the user opens the Body Appearance list")]
fn open_list(world: &mut BddWorld) {
    step_op(world, "body_properties", "open_list");
}

#[then("a scrollable list of named appearances is displayed")]
fn named_list(world: &mut BddWorld) {
    step_check(world, "body_properties", "named_list");
}

#[when("I choose Black")]
#[when("the user chooses Black")]
fn choose_black(world: &mut BddWorld) {
    step_op(world, "body_properties", "choose_black");
}

#[then("Body Appearance displays Black")]
fn displays_black(world: &mut BddWorld) {
    step_check(world, "body_properties", "displays_black");
}

#[then("Body Appearance displays As Part")]
fn displays_as_part(world: &mut BddWorld) {
    step_check(world, "body_properties", "displays_as_part");
}

#[when("I select Black in Body Appearance")]
#[when("the user selects Black in Body Appearance")]
fn select_black(world: &mut BddWorld) {
    step_op(world, "body_properties", "select_black");
}

#[when("I select As Part in Body Appearance")]
#[when("the user selects As Part in Body Appearance")]
fn select_as_part(world: &mut BddWorld) {
    step_op(world, "body_properties", "select_as_part");
}

#[when("I choose OK")]
fn choose_ok(world: &mut BddWorld) {
    step_op(world, "body_properties", "choose_ok");
}

#[then("the solid is displayed with the Black appearance")]
fn solid_black(world: &mut BddWorld) {
    step_check(world, "body_properties", "solid_black");
}

#[then("the solid is displayed with the part appearance")]
fn solid_part(world: &mut BddWorld) {
    step_check(world, "body_properties", "solid_part");
}

#[then("the body row remains selected in the model browser")]
fn row_selected(world: &mut BddWorld) {
    step_check(world, "body_properties", "row_selected");
}

#[when("I close the dialog using its title-bar close control")]
#[when("the user closes the dialog using its title-bar close control")]
fn close_control(world: &mut BddWorld) {
    step_op(world, "body_properties", "close_control");
}
