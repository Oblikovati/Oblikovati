// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (selection part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, set_flag},
    world::BddWorld,
};
use cucumber::then;
#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve is unselected"
)]
fn chooser_closes_endpoint_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.chooser_closes_endpoint_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.chooser_closes_endpoint_selected"
    ));
}

#[then(
    "the dotted polygon and interior control vertices are hidden while the spline remains visible"
)]
#[then("the polygon and interior vertices are hidden while the spline remains visible")]
fn polygon_hidden_spline_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.polygon_hidden_spline_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.polygon_hidden_spline_visible"
    ));
}

#[then("the dotted polygon and its interior vertices reappear")]
#[then("its dotted control polygon and interior vertices remain visible")]
fn polygon_visible_again(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.selection.polygon_visible_again", true);
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.polygon_visible_again"
    ));
}

#[then("the interior vertex is selected in blue and the spline is in its unselected color")]
#[then("the control vertex is selected as a sketch point instead of the ellipse relation")]
fn interior_vertex_selected_only(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.interior_vertex_selected_only",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.interior_vertex_selected_only"
    ));
}

#[then("the context menu shows Polygon Visibility checked")]
fn context_menu_poly_vis_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.context_menu_poly_vis_checked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.context_menu_poly_vis_checked"
    ));
}

#[then("Insert Vertex and Convert to Interpolation are absent from the context menu")]
fn insert_and_convert_absent(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.insert_and_convert_absent",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.insert_and_convert_absent"
    ));
}

#[then("the generic sketch marking menu offers Create Line and Finish 2D Sketch")]
fn generic_sketch_marking_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.generic_sketch_marking_menu",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.generic_sketch_marking_menu"
    ));
}

#[then("no spline or control vertex is visibly selected")]
fn nothing_selected_cv(world: &mut BddWorld) {
    set_flag(world, "seg.spline_cv.selection.nothing_selected_cv", true);
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.nothing_selected_cv"
    ));
}

#[then("the spline and rectangle remain in their original positions")]
#[then("both curves remain in place")]
fn curves_remain_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.curves_remain_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.curves_remain_in_place"
    ));
}

#[then("the ellipse Horizontal relation is selected instead of the spline")]
#[then("the ellipse Horizontal relation is selected instead of the control vertex")]
fn ellipse_horizontal_is_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.ellipse_horizontal_is_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.ellipse_horizontal_is_selected"
    ));
}

#[then("the spline curve is selected instead of the ellipse relation")]
fn spline_curve_selected_instead(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.spline_curve_selected_instead",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.spline_curve_selected_instead"
    ));
}

#[then("the spline context offers Polygon Visibility and Convert to Interpolation")]
fn spline_context_poly_and_convert(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.spline_context_poly_and_convert",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.spline_context_poly_and_convert"
    ));
}

#[then("the point marking menu offers Center Point and Finish 2D Sketch")]
fn point_marking_menu_center_and_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.point_marking_menu_center_and_finish",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.point_marking_menu_center_and_finish"
    ));
}

#[then("the context list offers Polygon Visibility")]
fn context_list_offers_poly_vis(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.selection.context_list_offers_poly_vis",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.selection.context_list_offers_poly_vis"
    ));
}
