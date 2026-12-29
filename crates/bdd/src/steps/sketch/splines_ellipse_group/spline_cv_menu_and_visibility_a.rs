// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (menu_and_visibility part a, #4306).

use super::{
    super::{dimensions_group::annotation, format_text_group::curve_format, pick},
    common, cv_planar, spline_draw,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The polygon of two vertices lies on the curve, thus only the menu can show it.
#[given("Polygon Visibility is checked for the two-vertex spline")]
fn polygon_row_checked_for_two_vertices(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    cv_planar::right_click_curve(world);
    cv_planar::polygon_row_is_checked(world);
    cv_planar::close_menu(world);
}

#[given("the curved fixture has Polygon Visibility checked")]
fn polygon_visibility_checked_given(world: &mut BddWorld) {
    cv_planar::ready_with_polygon(world);
    cv_planar::right_click_curve(world);
    cv_planar::polygon_row_is_checked(world);
}

#[when("the user open its recorded context menu")]
#[when("the user reopen the curve menu")]
fn open_or_reopen_curve_menu(world: &mut BddWorld) {
    cv_planar::close_menu(world);
    spline_draw::right_click_curve(world);
    expect::menu_open(world, true);
}

#[when("the user choose Convert to Interpolation from the curve context menu")]
fn choose_convert_to_interpolation(world: &mut BddWorld) {
    annotation::note_shape(world);
    spline_draw::choose_curve_menu(world, "Convert to Interpolation");
}

#[when("the user choose Properties")]
fn choose_properties(world: &mut BddWorld) {
    common::click_ui(world, "Properties");
}

#[when("the user click Polygon Visibility and reopen the curve menu")]
#[when("the user click it again and reopen the curve menu")]
fn toggle_polygon_visibility_and_reopen(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Polygon Visibility");
    spline_draw::right_click_curve(world);
}

#[when("the user toggle Polygon Visibility off")]
#[when("the user toggle it on again")]
fn toggle_polygon_visibility(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Polygon Visibility");
}

#[when("the user dismiss the menu and undo")]
fn dismiss_menu_and_undo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
    common::undo_step(world);
}

#[then("Insert Vertex and Convert to Interpolation are available")]
fn insert_and_convert_available(world: &mut BddWorld) {
    for row in ["Insert Vertex", "Convert to Interpolation"] {
        curve_format::row_is_offered(world, row);
    }
}

#[then("Close Loop is available and Polygon Visibility is checked")]
#[then("Close Loop and checked Polygon Visibility are visible")]
fn close_loop_and_checked_poly_vis(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Close Loop");
    cv_planar::polygon_row_is_checked(world);
}

#[then("no Close Spline toggle is visible in that menu")]
fn no_close_spline_in_menu(world: &mut BddWorld) {
    expect::text_absent(world, &["Close Spline"]);
}

#[then("Polygon Visibility is checked")]
fn polygon_visibility_is_checked(world: &mut BddWorld) {
    cv_planar::polygon_row_is_checked(world);
}

#[then("the dotted off-curve polygon disappears while the curve remains visible")]
fn polygon_hidden_curve_visible(world: &mut BddWorld) {
    cv_planar::only_curve_is_shown(world);
}
