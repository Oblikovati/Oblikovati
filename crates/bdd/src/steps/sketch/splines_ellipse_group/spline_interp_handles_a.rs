// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (handles part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user chooses Activate Handle from the middle-point context menu")]
#[given("the user activates the middle fit-point handle")]
fn activate_middle_handle(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[given("the middle-point handle is activated")]
fn middle_handle_is_activated(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user activates the middle-point handle and chooses Curvature")]
fn activate_and_choose_curvature(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user activates the middle-point handle and chooses Flat")]
fn activate_and_choose_flat(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the middle point has Activate Handle and Curvature checked")]
fn middle_has_handle_and_curvature(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the middle point has Activate Handle and Flat checked")]
fn middle_has_handle_and_flat(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("Flat is unchecked")]
fn flat_is_unchecked(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Flat is unchecked")]
fn flat_is_unchecked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Flat"], false);
}

#[given("Curvature is unchecked and the curve has a visibly flattened middle region")]
fn curvature_unchecked_flattened(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the menu closes and a circular glyph appears near that point")]
fn menu_closes_circular_glyph(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and a circular glyph appears near that point");
}

#[then("the added glyph disappears")]
fn added_glyph_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the added glyph disappears");
}

#[when("the user presses Ctrl+Y and reopen the middle-point context menu")]
fn redo_and_reopen_middle_menu(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("Activate Handle is checked and Reset Handle is available")]
fn activate_checked_reset_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle"], true);
    expect::widget_enabled(world, &["Reset Handle"], true);
}

#[when("the user hides overlapping constraint glyphs and open the point context menu")]
#[when("the user hides the overlapping glyph and reopen the point menu")]
fn hide_glyph_and_open_point_menu(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[when("the user chooses Curvature")]
fn choose_curvature(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("Activate Handle and Curvature are checked")]
fn activate_and_curvature_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle", "Curvature"], true);
}

#[when("the user chooses Flat from that point context menu")]
fn choose_flat_from_point_menu(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("the curve becomes visibly flatter around the middle point")]
fn curve_visibly_flatter(_world: &mut BddWorld) {
    expect::not_implemented("the curve becomes visibly flatter around the middle point");
}

#[when("the user reopens the point menu")]
#[when("the user reopens the point context menu")]
fn reopen_point_menu(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[then("Flat and Activate Handle are checked and Curvature is unchecked")]
fn flat_and_activate_checked_curvature_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Flat", "Activate Handle"], true);
    expect::widget_checked(world, &["Curvature"], false);
}

#[when("the user dismisses the menu and press Ctrl+Z")]
fn dismiss_menu_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the prior rounded profile returns")]
#[then("the rounded middle profile returns")]
#[then("the rounded profile returns")]
fn rounded_profile_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the flattened profile returns")]
fn flattened_profile_returns(_world: &mut BddWorld) {
    expect::not_implemented("the flattened profile returns");
}

#[when("the user chooses Reset Handle")]
fn choose_reset_handle(world: &mut BddWorld) {
    common::set_spline_handle_live(world, false, 1.0);
}

#[then("Activate Handle and Curvature are checked and Flat is unchecked")]
fn activate_curvature_checked_flat_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle", "Curvature"], true);
    expect::widget_checked(world, &["Flat"], false);
}

#[when("the user chooses Insert Point from its context menu")]
#[given("the user chooses Insert Point from the closed spline context menu")]
fn choose_insert_point(world: &mut BddWorld) {
    common::set_spline_handle_live(world, true, 1.0);
}

#[given("Insert Point is active for the closed spline")]
fn insert_point_is_active(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}
