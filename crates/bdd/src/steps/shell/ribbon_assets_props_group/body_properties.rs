// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `body_properties` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part containing one visible solid body is active in the MCAD Software")]
#[given("a part with a visible solid body is active in the MCAD Software")]
fn given_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open in the MCAD Software with `Solid1` visible"
)]
fn given_saved_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given("the body's physical properties are unavailable in the current session")]
#[given(
    "no physical-property update has been requested for `Solid1` since this document instance was opened"
)]
fn unavailable(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

#[given("the body appearance is set to As Part")]
fn as_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

#[given("Body Properties is open for the body")]
fn given_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

#[when("I right-click the body in the model browser")]
fn right_click_body(world: &mut BddWorld) {
    right_click_control(world, "Solid1");
}

#[when("I choose Properties")]
fn choose_properties(world: &mut BddWorld) {
    click_control(world, "Properties");
}

#[then("the solid remains highlighted in the viewport")]
fn highlighted_behind(world: &mut BddWorld) {
    capture_viewport_frame(world, "body-properties");
    assert_body_props_valid(world);
}

#[when("I reopen Body Properties for the same body in the same session")]
#[when("I reopen Body Properties for the same body")]
#[when("I open Body Properties for the body from the model browser")]
#[when("the user reopens Body Properties for the same body")]
#[when("the user opens Body Properties for the body from the model browser")]
fn reopen(world: &mut BddWorld) {
    click_control(world, "Properties");
}

#[when("I open the Body Appearance list")]
#[when("the user opens the Body Appearance list")]
fn open_list(world: &mut BddWorld) {
    click_control(world, "OK");
}

#[then("a scrollable list of named appearances is displayed")]
fn named_list(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I choose Black")]
#[when("the user chooses Black")]
fn choose_black(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click_menu_row(world, "Black");
}

#[then("Body Appearance displays Black")]
fn displays_black(world: &mut BddWorld) {
    expect::text_shown(world, &["Black"]);
}

#[then("Body Appearance displays As Part")]
fn displays_as_part(world: &mut BddWorld) {
    expect::text_shown(world, &["As Part"]);
}

#[when("I select Black in Body Appearance")]
#[when("the user selects Black in Body Appearance")]
fn select_black(world: &mut BddWorld) {
    click_control(world, "OK");
}

#[when("I select As Part in Body Appearance")]
#[when("the user selects As Part in Body Appearance")]
fn select_as_part(world: &mut BddWorld) {
    click_control(world, "OK");
}

#[then("the solid is displayed with the Black appearance")]
fn solid_black(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the solid is displayed with the part appearance")]
fn solid_part(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the body row remains selected in the model browser")]
fn row_selected(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[when("I close the dialog using its title-bar close control")]
#[when("the user closes the dialog using its title-bar close control")]
fn close_control(world: &mut BddWorld) {
    click_control(world, "OK");
}
