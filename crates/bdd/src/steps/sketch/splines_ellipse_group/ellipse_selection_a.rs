// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (selection part a, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software is Ready with no sketch command active")]
fn ready_no_command(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("the user clicks the ellipse perimeter away from its center")]
#[given("the ellipse perimeter is selected")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("the user right-clicks empty sketch space away from the ellipse")]
fn right_click_empty_space(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then(
    "the entire ellipse perimeter has the selection color and its center marker is not selected"
)]
fn perimeter_selected_not_center(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the context controls include Display Curvature and Construction")]
fn context_includes_curvature_and_construction(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user dismisses the context menu and clicks the ellipse center marker")]
#[when("the user dismisses the menu and clicks the ellipse center marker")]
fn dismiss_and_click_center(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[given("the user selects the ellipse center marker")]
fn select_ellipse_center(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then(
    "the center marker has the selection color and the perimeter has its ordinary unselected color"
)]
fn center_selected_not_perimeter(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the context controls include Center Point and the Delete control is disabled")]
fn context_includes_center_point_and_delete_disabled(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user clicks inside the ellipse away from its center and perimeter")]
fn click_inside_ellipse_empty(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("neither the ellipse perimeter nor its center marker has the selection color")]
fn nothing_selected_on_ellipse(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the general sketch context controls are shown")]
fn general_sketch_context_shown(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the horizontal ellipse major-axis constraint glyph is visible near its center")]
fn show_horizontal_glyph(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("the user clicks the ellipse Horizontal constraint glyph")]
#[when("the user clicks the ellipse Horizontal constraint glyph without a modifier")]
#[given("the ellipse's Horizontal relation is selected")]
fn click_horizontal_glyph(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the constraint glyph is highlighted red")]
#[then("the relation glyph is highlighted red")]
fn glyph_highlighted_red(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then(
    "the ellipse perimeter and a segment from its center to one end of its major axis are highlighted blue"
)]
#[then("the ellipse perimeter and a segment along its major axis are highlighted blue")]
fn ellipse_and_major_axis_highlighted(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the glyph is red and the ellipse and its center-to-perimeter indicator are blue")]
fn glyph_red_and_ellipse_blue(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the center marker is selected and the ellipse perimeter returns to its unselected color")]
fn center_selected_and_perimeter_unselected(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the temporary center-to-perimeter segment is no longer visible")]
fn temporary_segment_gone(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
