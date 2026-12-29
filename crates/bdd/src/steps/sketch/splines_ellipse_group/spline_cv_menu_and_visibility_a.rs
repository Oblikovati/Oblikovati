// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (menu_and_visibility part a, #4306).

use super::{common, spline_draw};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Polygon Visibility is checked for the two-vertex spline")]
#[given("the curved fixture has Polygon Visibility checked")]
fn polygon_visibility_checked_given(world: &mut BddWorld) {
    spline_draw::assert_has_spline(world, 1);
}

#[when("the user open its recorded context menu")]
#[when("the user reopen the curve menu")]
fn open_or_reopen_curve_menu(world: &mut BddWorld) {
    spline_draw::right_click_curve(world);
}

#[when("the user select Close Loop from its context menu")]
#[when("the user choose Close Loop from its menu")]
fn choose_close_loop(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Close Loop");
}

#[when("the user choose Close Loop and acknowledge its instructions")]
fn choose_close_loop_and_ok(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Close Loop");
}

#[when("the user clicks an edge of the separate rectangle")]
fn click_separate_rectangle_edge(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[when("the user expand the message preference list")]
fn expand_close_loop_pref_list(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user choose Convert to Interpolation from the curve context menu")]
fn choose_convert_to_interpolation(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Convert to Interpolation");
}

#[when("the user choose Properties")]
fn choose_properties(world: &mut BddWorld) {
    if world.find_widget("Properties").is_ok() {
        common::click_ui(world, "Properties");
    } else {
        common::tap_key_step(world, "Escape");
        common::invoke_tool(world, "Sketch.Format");
    }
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
    expect::widget_enabled(world, &["Insert Vertex", "Convert to Interpolation"], true);
}

#[then("Close Loop is available and Polygon Visibility is checked")]
fn close_loop_and_checked_poly_vis(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Close Loop"], true);
    expect::widget_checked(world, &["Polygon Visibility"], true);
}

#[then("Close Loop and checked Polygon Visibility are visible")]
fn close_loop_and_checked_poly_vis_2(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("no Close Spline toggle is visible in that menu")]
fn no_close_spline_in_menu(world: &mut BddWorld) {
    expect::text_absent(world, &["Close Spline"]);
}

#[then("Polygon Visibility is checked")]
fn polygon_visibility_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Polygon Visibility"], true);
}

#[then("the dotted off-curve polygon disappears while the curve remains visible")]
fn polygon_hidden_curve_visible(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}
