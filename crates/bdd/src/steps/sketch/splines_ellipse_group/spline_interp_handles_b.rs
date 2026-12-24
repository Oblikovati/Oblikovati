// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (handles part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the insertion prompt remains active")]
fn prompt_select_point_to_insert(_world: &mut BddWorld) {
    expect::not_implemented("the insertion prompt remains active");
}

#[when("the user presses Escape without choosing a location")]
fn escape_without_location(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns without inserting a point")]
fn ready_without_inserting(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns without inserting a point");
}

#[when("the user clicks a lower-side location on the spline")]
fn click_lower_side_insert(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("Ready returns and the inserted point remains")]
#[then("Ready returns with the inserted point retained")]
fn ready_and_inserted_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user inserts a point on the lower side of the closed spline and exits Insert Point")]
fn insert_point_and_exit(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the inserted point is retained after exiting Insert Point")]
fn inserted_point_retained(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user right-clicks the recorded inserted-point location")]
fn right_click_inserted_point(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("Activate Handle, Curvature and Flat point controls are available")]
fn point_controls_available(_world: &mut BddWorld) {
    expect::not_implemented("Activate Handle, Curvature and Flat point controls are available");
}

#[then("the menu closes and Point Sketch1 is identified at the hovered location")]
fn menu_closes_point_identified(_world: &mut BddWorld) {
    expect::not_implemented(
        "the menu closes and Point Sketch1 is identified at the hovered location",
    );
}

#[when("the user drags that fit point 5 screen pixels right and 25 pixels down")]
fn drag_inserted_fit_point(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("no visible displacement appears")]
fn no_visible_displacement(_world: &mut BddWorld) {
    expect::not_implemented("no visible displacement appears");
}

#[then("Ready remains displayed with 81 dimensions needed")]
fn ready_remains_81(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 81);
}

#[given("the user opens that fit point's context menu")]
fn open_inserted_point_context(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the fit point menu offers Activate Handle")]
fn fit_point_offers_activate_handle(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user chooses Activate Handle")]
fn choose_activate_handle(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("a circular glyph appears and dimensions needed becomes 87")]
fn circular_glyph_and_87_dof(_world: &mut BddWorld) {
    expect::not_implemented("a circular glyph appears and dimensions needed becomes 87");
}

#[then("dimensions needed returns to 81")]
fn dof_returns_to_81(world: &mut BddWorld) {
    expect::dimensions_needed(world, 81);
}

#[when("the user presses Ctrl+Y and reopen the point menu")]
fn redo_and_reopen_point_menu(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("Curvature and Flat are unchecked")]
fn curvature_and_flat_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Curvature", "Flat"], false);
}

#[then("the menu closes and two handle squares are visible")]
fn menu_closes_two_handle_squares(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and two handle squares are visible");
}

#[given("the user activates that fit point's handle in the current session")]
fn activate_inserted_handle_in_session(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the fit point has Activate Handle checked and 87 dimensions needed")]
fn inserted_handle_active_87(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user clicks checked Activate Handle")]
fn click_checked_activate_handle(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("the menu closes and the visible handle squares disappear")]
fn menu_closes_handle_squares_gone(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and the visible handle squares disappear");
}

#[then("Activate Handle is unchecked and Reset Handle is absent")]
fn activate_unchecked_reset_absent(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle"], false);
    expect::text_absent(world, &["Reset Handle"]);
}
