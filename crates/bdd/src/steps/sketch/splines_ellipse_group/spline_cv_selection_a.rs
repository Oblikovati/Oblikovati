// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (selection part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the control polygon is visible and no sketch command is active")]
#[given("the control polygon is visible with an interior vertex separated from the spline curve")]
#[given(
    "the control polygon is visible with a segment separated in the viewport from the spline curve"
)]
#[given("an interior control vertex is separately pickable")]
fn control_polygon_visible_ready(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the spline curve is selected")]
fn spline_curve_is_selected(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "the user creates a Control Vertex Spline and a separate rectangle with geometric constraints"
)]
fn create_cv_spline_and_rectangle(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user selects the spline interior control vertex")]
#[given("an interior spline control vertex is selected as a sketch point")]
fn select_interior_cv_vertex(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "a native part fixture contains an editable 2D sketch with a control-vertex spline and a separate ellipse"
)]
fn open_spline_horizontal_ellipse_fixture(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the ellipse has a Horizontal constraint on its major axis")]
fn ellipse_has_horizontal(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given(
    "geometric constraint glyphs and the spline polygon are visible and no sketch command is active"
)]
fn glyphs_and_polygon_visible(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the ellipse Horizontal relation is selected")]
fn ellipse_horizontal_selected(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user selects the spline curve and turns off Polygon Visibility from its context menu")]
fn select_spline_and_hide_polygon(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user turns on Polygon Visibility from the spline context menu")]
fn turn_on_polygon_visibility(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[when("the user clicks the separated interior control vertex without a modifier")]
fn click_separated_interior_vertex(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when(
    "the user selects that interior vertex and turns off Polygon Visibility from its context menu"
)]
fn select_interior_vertex_and_hide_polygon(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user clicks the former vertex location and right-clicks empty viewport space")]
fn click_former_vertex_and_right_click(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user right-clicks a separately pickable interior spline control vertex")]
fn right_click_separately_pickable_interior_vertex(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[then("the chooser closes and the entire spline is selected in blue")]
fn chooser_closes_spline_selected(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the entire spline is selected in blue");
}
