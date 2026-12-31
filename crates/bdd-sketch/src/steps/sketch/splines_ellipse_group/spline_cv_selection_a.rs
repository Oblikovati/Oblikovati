// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (selection part a, #4306).

use super::{
    super::{dimensions_group::annotation, pick, primitives_group::rect_tool},
    common, cv_planar, ellipse_fixture, ellipse_pick, spline_draw,
};
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the control polygon is visible and no sketch command is active")]
#[given("the control polygon is visible with an interior vertex separated from the spline curve")]
#[given(
    "the control polygon is visible with a segment separated in the viewport from the spline curve"
)]
#[given("an interior control vertex is separately pickable")]
fn control_polygon_visible_ready(world: &mut BddWorld) {
    cv_planar::ready_with_polygon(world);
}

#[given("the spline curve is selected")]
fn spline_curve_is_selected(world: &mut BddWorld) {
    cv_planar::click_curve(world);
}

#[given(
    "the user creates a Control Vertex Spline and a separate rectangle with geometric constraints"
)]
fn create_cv_spline_and_rectangle(world: &mut BddWorld) {
    cv_planar::create_four(world);
    spline_draw::add_separate_rectangle(world, false);
}

#[given("the user selects the spline interior control vertex")]
#[given("an interior spline control vertex is selected as a sketch point")]
fn select_interior_cv_vertex(world: &mut BddWorld) {
    spline_draw::click_middle_point(world);
    cv_planar::only_vertex_is_selected(world);
}

#[given(
    "a native part fixture contains an editable 2D sketch with a control-vertex spline and a separate ellipse"
)]
fn open_spline_horizontal_ellipse_fixture(world: &mut BddWorld) {
    ellipse_fixture::open(world, "horizontal-selection-candidate");
    common::add_spline(
        world,
        "controlSpline",
        // In the RIGHT view the curve goes from side to side, thus a menu does not cover all of it.
        &[[-30.0, -36.0], [-15.0, -20.0], [-15.0, 6.0], [-30.0, 14.0]],
    );
    rect_tool::leave(world);
    pick::look_at_sketch(world);
}

#[given("the ellipse has a Horizontal constraint on its major axis")]
fn ellipse_has_horizontal(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given(
    "geometric constraint glyphs and the spline polygon are visible and no sketch command is active"
)]
fn glyphs_and_polygon_visible(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_sketch_glyphs_visible(world, true);
    pick::look_at_sketch(world);
    annotation::note_shape(world);
}

#[given("the ellipse Horizontal relation is selected")]
fn ellipse_horizontal_selected(world: &mut BddWorld) {
    ellipse_pick::click_glyph(world);
}

#[when("the user selects the spline curve and turns off Polygon Visibility from its context menu")]
fn select_spline_and_hide_polygon(world: &mut BddWorld) {
    let curve = spline_draw::curve_pick_cm(world);
    cv_planar::switch_polygon(world, curve, false);
}

#[when("the user turns on Polygon Visibility from the spline context menu")]
fn turn_on_polygon_visibility(world: &mut BddWorld) {
    let curve = spline_draw::curve_pick_cm(world);
    cv_planar::switch_polygon(world, curve, true);
}

#[when("the user clicks the separated interior control vertex without a modifier")]
fn click_separated_interior_vertex(world: &mut BddWorld) {
    spline_draw::click_middle_point(world);
}

#[when(
    "the user selects that interior vertex and turns off Polygon Visibility from its context menu"
)]
fn select_interior_vertex_and_hide_polygon(world: &mut BddWorld) {
    let vertex = spline_draw::middle_point_cm(world);
    cv_planar::switch_polygon(world, vertex, false);
}

#[when("the user clicks the former vertex location and right-clicks empty viewport space")]
fn click_former_vertex_and_right_click(world: &mut BddWorld) {
    spline_draw::click_middle_point(world);
    cv_planar::open_menu_beside(world);
}

#[when("the user right-clicks a separately pickable interior spline control vertex")]
fn right_click_separately_pickable_interior_vertex(world: &mut BddWorld) {
    spline_draw::right_click_middle_point(world);
}

#[then("the chooser closes and the entire spline is selected in blue")]
fn chooser_closes_spline_selected(world: &mut BddWorld) {
    cv_planar::only_curve_is_selected(world);
}
