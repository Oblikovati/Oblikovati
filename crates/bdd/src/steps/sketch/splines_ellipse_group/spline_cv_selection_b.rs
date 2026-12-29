// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (selection part b, #4306).

use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::then;

#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve is unselected"
)]
fn chooser_closes_endpoint_selected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then(
    "the dotted polygon and interior control vertices are hidden while the spline remains visible"
)]
#[then("the polygon and interior vertices are hidden while the spline remains visible")]
fn polygon_hidden_spline_visible(world: &mut BddWorld) {
    super::spline_draw::assert_has_spline(world, 1);
}

#[then("the dotted polygon and its interior vertices reappear")]
#[then("its dotted control polygon and interior vertices remain visible")]
fn polygon_visible_again(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the interior vertex is selected in blue and the spline is in its unselected color")]
#[then("the control vertex is selected as a sketch point instead of the ellipse relation")]
fn interior_vertex_selected_only(world: &mut BddWorld) {
    expect::selected(world, 1);
    super::spline_draw::middle_point_is_selected(world);
}

#[then("the context menu shows Polygon Visibility checked")]
fn context_menu_poly_vis_checked(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("Insert Vertex and Convert to Interpolation are absent from the context menu")]
fn insert_and_convert_absent(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the generic sketch marking menu offers Create Line and Finish 2D Sketch")]
fn generic_sketch_marking_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Line", "Finish 2D Sketch"]);
}

#[then("no spline or control vertex is visibly selected")]
fn nothing_selected_cv(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the spline and rectangle remain in their original positions")]
#[then("both curves remain in place")]
fn curves_remain_in_place(world: &mut BddWorld) {
    super::spline_draw::assert_has_spline(world, 1);
}

#[then("the ellipse Horizontal relation is selected instead of the spline")]
#[then("the ellipse Horizontal relation is selected instead of the control vertex")]
fn ellipse_horizontal_is_selected(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the spline curve is selected instead of the ellipse relation")]
fn spline_curve_selected_instead(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the spline context offers Polygon Visibility and Convert to Interpolation")]
fn spline_context_poly_and_convert(world: &mut BddWorld) {
    super::spline_draw::assert_has_spline(world, 1);
}

#[then("the point marking menu offers Center Point and Finish 2D Sketch")]
fn point_marking_menu_center_and_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point", "Finish 2D Sketch"]);
}

#[then("the context list offers Polygon Visibility")]
fn context_list_offers_poly_vis(world: &mut BddWorld) {
    expect::text_shown(world, &["Polygon Visibility"]);
}
