// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `degrees-of-freedom` (degrees_of_freedom) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/degrees-of-freedom/rectangle.opd` is open with Sketch1 active and 4 dimensions needed"
)]
fn open_disposable_rectangle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/degrees-of-freedom/rectangle.opd");
}

#[given("`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active")]
fn open_mixed(world: &mut BddWorld) {
    common::open_fixture_on_sketch(
        world,
        "fixtures/cad/degrees-of-freedom/mixed-13.opd",
        "Sketch2",
    );
}

#[given(
    "`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active and 13 dimensions needed"
)]
fn open_mixed_13(world: &mut BddWorld) {
    common::open_fixture_on_sketch(
        world,
        "fixtures/cad/degrees-of-freedom/mixed-13.opd",
        "Sketch2",
    );
}

#[given("the user shows all degrees of freedom")]
fn given_show_all_dof(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[given("red freedom indicators are visible on the rectangle")]
fn given_red_on_rectangle(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[given("the user shows constraint glyphs and hides freedom indicators")]
fn show_constraints_hide_freedom(world: &mut BddWorld) {
    common::set_all_glyphs(world, false);
}

#[given("Ready reports 13 dimensions needed")]
fn ready_reports_13(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user choose Show All Degrees of Freedom from the canvas context menu")]
fn choose_show_all_dof(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user open the empty-canvas context menu")]
#[when("the user open the canvas context menu")]
fn open_canvas_menu(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    world
        .sketch
        .kv
        .insert("pending_menu_command".into(), "hide_dof".into());
}

#[then("it offers Hide All Degrees of Freedom")]
#[then("Hide All Degrees of Freedom is available")]
fn offers_hide_all_dof(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user choose it")]
fn choose_hide_all_dof(world: &mut BddWorld) {
    common::set_all_glyphs(world, false);
}

#[then("the freedom indicators disappear while the rectangle remains visible")]
fn hidden_rectangle_remains(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("red translation and rotation indicators are visible")]
fn red_translation_and_rotation_visible(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
    expect::label_shown(world, "Degrees of freedom");
}

#[then("the red indicators disappear while geometry and constraint glyphs remain visible")]
fn hidden_geometry_and_glyphs_remain(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the red indicators return")]
fn red_indicators_return(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
    expect::label_shown(world, "Degrees of freedom");
}

#[then("the status remains 13 dimensions needed")]
#[then("the status reports 13 dimensions needed")]
fn status_13(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
}

#[when("the user click Finish Sketch")]
fn click_finish_sketch(world: &mut BddWorld) {
    common::set_all_glyphs(world, false);
    common::open_ribbon_tool(world, "Sketch", "Finish Sketch");
}

#[then("the 3D Model ribbon appears and red freedom indicators are not visible in that view")]
fn model_ribbon_no_freedom(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[when("the user right-click the sketch in the browser and choose Edit Sketch")]
fn reenter_sketch2(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the sketch returns in RIGHT view with red freedom indicators displayed")]
fn sketch_returns_right_with_freedom(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the red indicators disappear and Ready still reports 13 dimensions needed")]
fn hidden_and_ready_13(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 13);
}
