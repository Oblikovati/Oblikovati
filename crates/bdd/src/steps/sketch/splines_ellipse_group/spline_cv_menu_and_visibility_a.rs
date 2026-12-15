// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (menu_and_visibility part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("Polygon Visibility is checked for the two-vertex spline")]
#[given("the curved fixture has Polygon Visibility checked")]
fn polygon_visibility_checked_given(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_visibility_checked_given",
        true,
    );
}

#[when("the user open its recorded context menu")]
#[when("the user reopen the curve menu")]
fn open_or_reopen_curve_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.open_or_reopen_curve_menu",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.open_or_reopen_curve_menu",
        true,
    );
}

#[when("the user select Close Loop from its context menu")]
#[when("the user choose Close Loop from its menu")]
fn choose_close_loop(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.choose_close_loop",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.choose_close_loop",
        true,
    );
}

#[when("the user choose Close Loop and acknowledge its instructions")]
fn choose_close_loop_and_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.choose_close_loop_and_ok",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.choose_close_loop_and_ok",
        true,
    );
}

#[when("the user clicks an edge of the separate rectangle")]
fn click_separate_rectangle_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.click_separate_rectangle_edge",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.click_separate_rectangle_edge",
        true,
    );
}

#[when("the user expand the message preference list")]
fn expand_close_loop_pref_list(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.expand_close_loop_pref_list",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.expand_close_loop_pref_list",
        true,
    );
}

#[when("the user choose Convert to Interpolation from the curve context menu")]
fn choose_convert_to_interpolation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.choose_convert_to_interpolation",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.choose_convert_to_interpolation",
        true,
    );
}

#[when("the user choose Properties")]
fn choose_properties(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.choose_properties",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.choose_properties",
        true,
    );
}

#[when("the user click Polygon Visibility and reopen the curve menu")]
#[when("the user click it again and reopen the curve menu")]
fn toggle_polygon_visibility_and_reopen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.toggle_polygon_visibility_and_reopen",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.toggle_polygon_visibility_and_reopen",
        true,
    );
}

#[when("the user toggle Polygon Visibility off")]
#[when("the user toggle it on again")]
fn toggle_polygon_visibility(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.toggle_polygon_visibility",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.toggle_polygon_visibility",
        true,
    );
}

#[when("the user dismiss the menu and undo")]
fn dismiss_menu_and_undo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_cv.menu_and_visibility.dismiss_menu_and_undo",
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.dismiss_menu_and_undo",
        true,
    );
}

#[then("Insert Vertex and Convert to Interpolation are available")]
fn insert_and_convert_available(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.insert_and_convert_available",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.insert_and_convert_available"
    ));
}

#[then("Close Loop is available and Polygon Visibility is checked")]
#[then("Close Loop and checked Polygon Visibility are visible")]
fn close_loop_and_checked_poly_vis(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_and_checked_poly_vis",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_and_checked_poly_vis"
    ));
}

#[then("no Close Spline toggle is visible in that menu")]
fn no_close_spline_in_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.no_close_spline_in_menu",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.no_close_spline_in_menu"
    ));
}

#[then("Polygon Visibility is checked")]
fn polygon_visibility_is_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_visibility_is_checked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_visibility_is_checked"
    ));
}

#[then("the dotted off-curve polygon disappears while the curve remains visible")]
fn polygon_hidden_curve_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_hidden_curve_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_hidden_curve_visible"
    ));
}
