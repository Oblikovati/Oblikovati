// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (selection part a, #4306, #4430).

use super::ellipse_pick;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software is Ready with no sketch command active")]
fn ready_no_command(world: &mut BddWorld) {
    ellipse_pick::ready(world);
}

#[when("the user clicks the ellipse perimeter away from its center")]
#[given("the ellipse perimeter is selected")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    ellipse_pick::click_curve(world);
    expect::selected(world, 1);
}

#[when("the user right-clicks empty sketch space away from the ellipse")]
fn right_click_empty_space(world: &mut BddWorld) {
    ellipse_pick::open_menu_outside(world);
}

#[then(
    "the entire ellipse perimeter has the selection color and its center marker is not selected"
)]
fn perimeter_selected_not_center(world: &mut BddWorld) {
    ellipse_pick::curve_is_blue(world, true);
    ellipse_pick::center_is_blue(world, false);
}

#[then("the context controls include Display Curvature and Construction")]
fn context_includes_curvature_and_construction(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature", "Construction"]);
}

#[when("the user dismisses the context menu and clicks the ellipse center marker")]
#[when("the user dismisses the menu and clicks the ellipse center marker")]
fn dismiss_and_click_center(world: &mut BddWorld) {
    ellipse_pick::close_menu(world);
    ellipse_pick::click_center(world);
}

#[given("the user selects the ellipse center marker")]
fn select_ellipse_center(world: &mut BddWorld) {
    ellipse_pick::click_center(world);
    expect::selected(world, 1);
}

#[then(
    "the center marker has the selection color and the perimeter has its ordinary unselected color"
)]
#[then("the center marker is selected and the ellipse perimeter returns to its unselected color")]
fn center_selected_not_perimeter(world: &mut BddWorld) {
    expect::selected(world, 1);
    ellipse_pick::center_is_blue(world, true);
    ellipse_pick::curve_is_blue(world, false);
}

#[then("the context controls include Center Point and the Delete control is disabled")]
fn context_includes_center_point_and_delete_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point"]);
    expect::widget_enabled(world, &["Delete"], false);
}

#[when("the user clicks inside the ellipse away from its center and perimeter")]
fn click_inside_ellipse_empty(world: &mut BddWorld) {
    ellipse_pick::click_inside(world);
}

#[then("neither the ellipse perimeter nor its center marker has the selection color")]
fn nothing_selected_on_ellipse(world: &mut BddWorld) {
    expect::selected(world, 0);
    ellipse_pick::center_is_blue(world, false);
    ellipse_pick::curve_is_blue(world, false);
}

#[then("the general sketch context controls are shown")]
fn general_sketch_context_shown(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Show All Constraints", "Finish 2D Sketch"]);
    expect::text_absent(world, &["Delete Constraints"]);
}

#[given("the horizontal ellipse major-axis constraint glyph is visible near its center")]
fn show_horizontal_glyph(world: &mut BddWorld) {
    ellipse_pick::ready(world);
    super::common::tap_key_step(world, "F8");
    ellipse_pick::glyph_is_plain(world);
}

#[when("the user clicks the ellipse Horizontal constraint glyph")]
#[when("the user clicks the ellipse Horizontal constraint glyph without a modifier")]
#[given("the ellipse's Horizontal relation is selected")]
fn click_horizontal_glyph(world: &mut BddWorld) {
    ellipse_pick::click_glyph(world);
    expect::selected(world, 1);
}

#[then("the constraint glyph is highlighted red")]
#[then("the relation glyph is highlighted red")]
fn glyph_highlighted_red(world: &mut BddWorld) {
    ellipse_pick::glyph_is_red(world);
}

#[then(
    "the ellipse perimeter and a segment from its center to one end of its major axis are highlighted blue"
)]
#[then("the ellipse perimeter and a segment along its major axis are highlighted blue")]
fn ellipse_and_major_axis_highlighted(world: &mut BddWorld) {
    ellipse_pick::curve_is_blue(world, true);
    ellipse_pick::indicator_is_shown(world, true);
}

#[then("the glyph is red and the ellipse and its center-to-perimeter indicator are blue")]
fn glyph_red_and_ellipse_blue(world: &mut BddWorld) {
    ellipse_pick::glyph_is_red(world);
    ellipse_and_major_axis_highlighted(world);
}

#[then("the temporary center-to-perimeter segment is no longer visible")]
fn temporary_segment_gone(world: &mut BddWorld) {
    ellipse_pick::indicator_is_shown(world, false);
}
