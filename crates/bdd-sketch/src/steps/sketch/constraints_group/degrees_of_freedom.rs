// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `degrees-of-freedom` (degrees_of_freedom) Cucumber steps (#4306).

use super::{common, freedom_marks, relation_tool};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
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
#[when("the user choose Show All Degrees of Freedom from the canvas context menu")]
#[when("the user open the empty-canvas context menu and choose Show All Degrees of Freedom")]
fn show_all_dof(world: &mut BddWorld) {
    freedom_marks::choose(world, freedom_marks::SHOW);
}

#[given("freedom indicators are hidden")]
fn freedom_indicators_hidden(world: &mut BddWorld) {
    freedom_marks::are_on_rectangle(world, false);
    freedom_marks::is_offered(world, freedom_marks::SHOW);
}

#[given("red freedom indicators are visible on the rectangle")]
#[then("red arrows appear at the rectangle corners and side midpoints")]
fn red_on_rectangle(world: &mut BddWorld) {
    freedom_marks::are_on_rectangle(world, true);
}

#[then(expr = "the status remains Ready with {int} dimensions needed")]
fn status_remains_ready(world: &mut BddWorld, count: i64) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, count);
}

#[given("the user shows constraint glyphs and hides freedom indicators")]
fn show_constraints_hide_freedom(world: &mut BddWorld) {
    common::tap_key_step(world, "F8");
    freedom_marks::relation_marks_remain(world);
    freedom_marks::are_on_free_geometry(world, false);
}

#[given("Ready reports 13 dimensions needed")]
fn ready_reports_13(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
}

#[when("the user open the empty-canvas context menu")]
#[when("the user open the canvas context menu")]
fn open_canvas_menu(world: &mut BddWorld) {
    freedom_marks::open_menu(world);
}

#[then("it offers Hide All Degrees of Freedom")]
#[then("Hide All Degrees of Freedom is available")]
fn offers_hide_all_dof(world: &mut BddWorld) {
    expect::widget_enabled(world, &[freedom_marks::HIDE], true);
    relation_tool::note_offered_row(world, freedom_marks::HIDE);
}

#[when("the user choose it")]
fn choose_hide_all_dof(world: &mut BddWorld) {
    relation_tool::choose_offered_row(world);
}

#[then("the freedom indicators disappear while the rectangle remains visible")]
fn hidden_rectangle_remains(world: &mut BddWorld) {
    freedom_marks::are_on_rectangle(world, false);
    trace::is_unchanged(world);
}

#[then("red translation and rotation indicators are visible")]
#[then("the red indicators return")]
fn red_indicators_visible(world: &mut BddWorld) {
    freedom_marks::are_on_free_geometry(world, true);
}

#[then("the red indicators disappear while geometry and constraint glyphs remain visible")]
fn hidden_geometry_and_glyphs_remain(world: &mut BddWorld) {
    freedom_marks::are_on_free_geometry(world, false);
    freedom_marks::relation_marks_remain(world);
    trace::is_unchanged(world);
}

#[then("the status remains 13 dimensions needed")]
#[then("the status reports 13 dimensions needed")]
fn status_13(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
}

#[when("the user click Finish Sketch")]
fn click_finish_sketch(world: &mut BddWorld) {
    common::open_ribbon_tool(world, "Sketch", "Finish Sketch");
    expect::text_absent(world, &["Finish Sketch"]);
}

#[then("the 3D Model ribbon appears and red freedom indicators are not visible in that view")]
fn model_ribbon_no_freedom(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model"]);
    freedom_marks::are_nowhere(world);
}

#[when("the user right-click the sketch in the browser and choose Edit Sketch")]
fn reenter_sketch2(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch2", "Edit Sketch");
}

#[then("the sketch returns in RIGHT view with red freedom indicators displayed")]
fn sketch_returns_right_with_freedom(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch2");
    expect::standard_view(world, "right");
    freedom_marks::are_on_free_geometry(world, true);
}

#[then("the red indicators disappear and Ready still reports 13 dimensions needed")]
fn hidden_and_ready_13(world: &mut BddWorld) {
    freedom_marks::are_on_free_geometry(world, false);
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 13);
}
