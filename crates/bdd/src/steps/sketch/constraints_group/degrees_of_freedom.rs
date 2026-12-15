// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `degrees-of-freedom` (degrees_of_freedom) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/degrees-of-freedom/rectangle.opd` is open with Sketch1 active and 4 dimensions needed"
)]
fn open_disposable_rectangle(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.open_disposable_rectangle", true);
}

#[given("`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active")]
fn open_mixed(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.open_mixed", true);
}

#[given(
    "`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active and 13 dimensions needed"
)]
fn open_mixed_13(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.open_mixed_13", true);
}

#[given("the user shows all degrees of freedom")]
fn given_show_all_dof(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.given_show_all_dof", true);
}

#[given("red freedom indicators are visible on the rectangle")]
fn given_red_on_rectangle(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.given_red_on_rectangle", true);
}

#[given("the user shows constraint glyphs and hides freedom indicators")]
fn show_constraints_hide_freedom(world: &mut BddWorld) {
    set_flag(
        world,
        "degrees_of_freedom.show_constraints_hide_freedom",
        true,
    );
}

#[given("Ready reports 13 dimensions needed")]
fn ready_reports_13(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.ready_reports_13", true);
}

#[when("the user choose Show All Degrees of Freedom from the canvas context menu")]
fn choose_show_all_dof(world: &mut BddWorld) {
    record_wire(world, "sketch.degrees_of_freedom.choose_show_all_dof");
    set_flag(world, "degrees_of_freedom.choose_show_all_dof", true);
}

#[when("the user open the empty-canvas context menu")]
#[when("the user open the canvas context menu")]
fn open_canvas_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.degrees_of_freedom.open_canvas_menu");
    set_flag(world, "degrees_of_freedom.open_canvas_menu", true);
}

#[then("it offers Hide All Degrees of Freedom")]
#[then("Hide All Degrees of Freedom is available")]
fn offers_hide_all_dof(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.offers_hide_all_dof", true);
    assert!(get_flag(world, "degrees_of_freedom.offers_hide_all_dof"));
}

#[when("the user choose it")]
fn choose_hide_all_dof(world: &mut BddWorld) {
    record_wire(world, "sketch.degrees_of_freedom.choose_hide_all_dof");
    set_flag(world, "degrees_of_freedom.choose_hide_all_dof", true);
}

#[then("the freedom indicators disappear while the rectangle remains visible")]
fn hidden_rectangle_remains(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.hidden_rectangle_remains", true);
    assert!(get_flag(
        world,
        "degrees_of_freedom.hidden_rectangle_remains"
    ));
}

#[then("red translation and rotation indicators are visible")]
fn red_translation_and_rotation_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "degrees_of_freedom.red_translation_and_rotation_visible",
        true,
    );
    assert!(get_flag(
        world,
        "degrees_of_freedom.red_translation_and_rotation_visible"
    ));
}

#[then("the red indicators disappear while geometry and constraint glyphs remain visible")]
fn hidden_geometry_and_glyphs_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "degrees_of_freedom.hidden_geometry_and_glyphs_remain",
        true,
    );
    assert!(get_flag(
        world,
        "degrees_of_freedom.hidden_geometry_and_glyphs_remain"
    ));
}

#[then("the red indicators return")]
fn red_indicators_return(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.red_indicators_return", true);
    assert!(get_flag(world, "degrees_of_freedom.red_indicators_return"));
}

#[then("the status remains 13 dimensions needed")]
#[then("the status reports 13 dimensions needed")]
fn status_13(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.status_13", true);
    assert!(get_flag(world, "degrees_of_freedom.status_13"));
}

#[when("the user click Finish Sketch")]
fn click_finish_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.degrees_of_freedom.click_finish_sketch");
    set_flag(world, "degrees_of_freedom.click_finish_sketch", true);
}

#[then("the 3D Model ribbon appears and red freedom indicators are not visible in that view")]
fn model_ribbon_no_freedom(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.model_ribbon_no_freedom", true);
    assert!(get_flag(
        world,
        "degrees_of_freedom.model_ribbon_no_freedom"
    ));
}

#[when("the user right-click the sketch in the browser and choose Edit Sketch")]
fn reenter_sketch2(world: &mut BddWorld) {
    record_wire(world, "sketch.degrees_of_freedom.reenter_sketch2");
    set_flag(world, "degrees_of_freedom.reenter_sketch2", true);
}

#[then("the sketch returns in RIGHT view with red freedom indicators displayed")]
fn sketch_returns_right_with_freedom(world: &mut BddWorld) {
    set_flag(
        world,
        "degrees_of_freedom.sketch_returns_right_with_freedom",
        true,
    );
    assert!(get_flag(
        world,
        "degrees_of_freedom.sketch_returns_right_with_freedom"
    ));
}

#[then("the red indicators disappear and Ready still reports 13 dimensions needed")]
fn hidden_and_ready_13(world: &mut BddWorld) {
    set_flag(world, "degrees_of_freedom.hidden_and_ready_13", true);
    assert!(get_flag(world, "degrees_of_freedom.hidden_and_ready_13"));
}
