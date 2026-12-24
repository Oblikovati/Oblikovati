// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (selection part b, #4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve is unselected"
)]
fn chooser_closes_endpoint_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the chooser closes and the endpoint is selected in blue while the spline curve is unselected",
    );
}

#[then(
    "the dotted polygon and interior control vertices are hidden while the spline remains visible"
)]
#[then("the polygon and interior vertices are hidden while the spline remains visible")]
fn polygon_hidden_spline_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dotted polygon and its interior vertices reappear")]
#[then("its dotted control polygon and interior vertices remain visible")]
fn polygon_visible_again(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the interior vertex is selected in blue and the spline is in its unselected color")]
#[then("the control vertex is selected as a sketch point instead of the ellipse relation")]
fn interior_vertex_selected_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the context menu shows Polygon Visibility checked")]
fn context_menu_poly_vis_checked(_world: &mut BddWorld) {
    expect::not_implemented("the context menu shows Polygon Visibility checked");
}

#[then("Insert Vertex and Convert to Interpolation are absent from the context menu")]
fn insert_and_convert_absent(_world: &mut BddWorld) {
    expect::not_implemented(
        "Insert Vertex and Convert to Interpolation are absent from the context menu",
    );
}

#[then("the generic sketch marking menu offers Create Line and Finish 2D Sketch")]
fn generic_sketch_marking_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Line", "Finish 2D Sketch"]);
}

#[then("no spline or control vertex is visibly selected")]
fn nothing_selected_cv(_world: &mut BddWorld) {
    expect::not_implemented("no spline or control vertex is visibly selected");
}

#[then("the spline and rectangle remain in their original positions")]
#[then("both curves remain in place")]
fn curves_remain_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ellipse Horizontal relation is selected instead of the spline")]
#[then("the ellipse Horizontal relation is selected instead of the control vertex")]
fn ellipse_horizontal_is_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the spline curve is selected instead of the ellipse relation")]
fn spline_curve_selected_instead(_world: &mut BddWorld) {
    expect::not_implemented("the spline curve is selected instead of the ellipse relation");
}

#[then("the spline context offers Polygon Visibility and Convert to Interpolation")]
fn spline_context_poly_and_convert(_world: &mut BddWorld) {
    expect::not_implemented(
        "the spline context offers Polygon Visibility and Convert to Interpolation",
    );
}

#[then("the point marking menu offers Center Point and Finish 2D Sketch")]
fn point_marking_menu_center_and_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point", "Finish 2D Sketch"]);
}

#[then("the context list offers Polygon Visibility")]
fn context_list_offers_poly_vis(world: &mut BddWorld) {
    expect::text_shown(world, &["Polygon Visibility"]);
}
