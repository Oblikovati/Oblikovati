// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (handles part a, #4306).

use super::{common, handle_shape, spline_draw};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The menu of the middle fit point has a check mark at each of `rows`. The menu closes again.
fn middle_rows_are_checked(world: &mut BddWorld, rows: &[&str]) {
    spline_draw::open_middle_point_menu(world);
    expect::widget_checked(world, rows, true);
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
}

/// The menu of the middle fit point has no check mark at `row`. The menu closes again.
fn middle_row_is_unchecked(world: &mut BddWorld, row: &str) {
    spline_draw::open_middle_point_menu(world);
    expect::widget_checked(world, &[row], false);
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
}

#[when("the user chooses Activate Handle from the middle-point context menu")]
#[given("the user activates the middle fit-point handle")]
fn activate_middle_handle(world: &mut BddWorld) {
    spline_draw::choose_middle_point_menu(world, "Activate Handle");
}

#[given("the middle-point handle is activated")]
fn middle_handle_is_activated(world: &mut BddWorld) {
    middle_rows_are_checked(world, &["Activate Handle"]);
}

#[given("the user activates the middle-point handle and chooses Curvature")]
fn activate_and_choose_curvature(world: &mut BddWorld) {
    spline_draw::choose_middle_point_menu(world, "Activate Handle");
    spline_draw::choose_middle_point_menu(world, "Curvature");
}

#[given("the user activates the middle-point handle and chooses Flat")]
fn activate_and_choose_flat(world: &mut BddWorld) {
    spline_draw::choose_middle_point_menu(world, "Activate Handle");
    handle_shape::note_rounded(world);
    spline_draw::choose_middle_point_menu(world, "Flat");
}

#[given("the middle point has Activate Handle and Curvature checked")]
fn middle_has_handle_and_curvature(world: &mut BddWorld) {
    middle_rows_are_checked(world, &["Activate Handle", "Curvature"]);
    handle_shape::note_rounded(world);
}

#[given("the middle point has Activate Handle and Flat checked")]
fn middle_has_handle_and_flat(world: &mut BddWorld) {
    middle_rows_are_checked(world, &["Activate Handle", "Flat"]);
}

#[given("Flat is unchecked")]
fn flat_is_unchecked(world: &mut BddWorld) {
    middle_row_is_unchecked(world, "Flat");
}

#[then("Flat is unchecked")]
fn flat_is_unchecked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Flat"], false);
}

#[given("Curvature is unchecked and the curve has a visibly flattened middle region")]
fn curvature_unchecked_flattened(world: &mut BddWorld) {
    middle_row_is_unchecked(world, "Curvature");
    handle_shape::is_flatter(world);
}

#[then("the menu closes and a circular glyph appears near that point")]
fn menu_closes_circular_glyph(world: &mut BddWorld) {
    expect::menu_open(world, false);
    handle_shape::glyph_is_shown(world, true);
}

#[then("the added glyph disappears")]
fn added_glyph_disappears(world: &mut BddWorld) {
    handle_shape::glyph_is_shown(world, false);
}

#[when("the user presses Ctrl+Y and reopen the middle-point context menu")]
fn redo_and_reopen_middle_menu(world: &mut BddWorld) {
    common::redo_step(world);
    spline_draw::open_middle_point_menu(world);
}

#[then("Activate Handle is checked and Reset Handle is available")]
fn activate_checked_reset_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle"], true);
    expect::widget_enabled(world, &["Reset Handle"], true);
}

#[when("the user hides overlapping constraint glyphs and open the point context menu")]
#[when("the user hides the overlapping glyph and reopen the point menu")]
fn hide_glyph_and_open_point_menu(world: &mut BddWorld) {
    common::set_sketch_glyphs_visible(world, false);
    spline_draw::open_middle_point_menu(world);
}

#[when("the user chooses Curvature")]
fn choose_curvature(world: &mut BddWorld) {
    spline_draw::choose_middle_point_menu(world, "Curvature");
}

#[then("Activate Handle and Curvature are checked")]
fn activate_and_curvature_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle", "Curvature"], true);
}

#[when("the user chooses Flat from that point context menu")]
fn choose_flat_from_point_menu(world: &mut BddWorld) {
    spline_draw::choose_middle_point_menu(world, "Flat");
}

#[then("the curve becomes visibly flatter around the middle point")]
fn curve_visibly_flatter(world: &mut BddWorld) {
    handle_shape::is_flatter(world);
}

#[when("the user reopens the point context menu")]
fn reopen_point_menu(world: &mut BddWorld) {
    spline_draw::open_middle_point_menu(world);
}

#[then("Flat and Activate Handle are checked and Curvature is unchecked")]
fn flat_and_activate_checked_curvature_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Flat", "Activate Handle"], true);
    expect::widget_checked(world, &["Curvature"], false);
}

#[when("the user dismisses the menu and press Ctrl+Z")]
fn dismiss_menu_and_undo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
}

#[then("the prior rounded profile returns")]
#[then("the rounded middle profile returns")]
#[then("the rounded profile returns")]
fn rounded_profile_returns(world: &mut BddWorld) {
    handle_shape::is_rounded_again(world);
}

#[then("the flattened profile returns")]
fn flattened_profile_returns(world: &mut BddWorld) {
    handle_shape::is_flat_again(world);
}

#[when("the user chooses Reset Handle")]
fn choose_reset_handle(world: &mut BddWorld) {
    spline_draw::choose_middle_point_menu(world, "Reset Handle");
}

#[then("Activate Handle and Curvature are checked and Flat is unchecked")]
fn activate_curvature_checked_flat_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Activate Handle", "Curvature"], true);
    expect::widget_checked(world, &["Flat"], false);
}

#[when("the user chooses Insert Point from its context menu")]
#[given("the user chooses Insert Point from the closed spline context menu")]
fn choose_insert_point(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Point");
    expect::status(world, &["Select point to insert"]);
}

#[given("Insert Point is active for the closed spline")]
fn insert_point_is_active(world: &mut BddWorld) {
    expect::status(world, &["Select point to insert"]);
}
