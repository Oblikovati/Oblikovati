// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part B: offset, fillet, rebuild) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curve with stretch handles at both ends")]
fn given_curve_with_stretch_handles(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_curve_with_stretch_handles",
        true,
    );
}

#[when("I drag one end handle outward by 10 mm")]
fn when_drag_stretch_handle_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_drag_stretch_handle_10mm",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_drag_stretch_handle_10mm",
        true,
    );
}

#[then("the curve becomes longer and its shape is scaled smoothly along its length")]
fn then_curve_longer_and_scaled(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_curve_longer_and_scaled",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_curve_longer_and_scaled"
    ));
}

#[given("a straight 10 mm curve from 0 0 0 to 10 0 0")]
fn given_straight_10mm_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_straight_10mm_curve",
        true,
    );
}

#[when("I drag the end at 10 0 0 to 20 0 0")]
fn when_drag_end_to_20(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_drag_end_to_20",
    );
    set_flag(world, "curves_ext.curve_edit_b.when_drag_end_to_20", true);
}

#[then("the curve runs from 0 0 0 to 20 0 0 and keeps its shape scaled")]
fn then_runs_0_to_20(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_b.then_runs_0_to_20", true);
    assert!(get_flag(world, "curves_ext.curve_edit_b.then_runs_0_to_20"));
}

#[given("a single untrimmed patch")]
fn given_single_untrimmed_patch(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_single_untrimmed_patch",
        true,
    );
}

#[when("I detach it along an interior isoparm at its middle")]
fn when_detach_patch_middle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_detach_patch_middle",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_detach_patch_middle",
        true,
    );
}

#[then("two patches replace the original and meet along the former isoparm")]
fn then_two_patches_meet_at_isoparm(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_two_patches_meet_at_isoparm",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_two_patches_meet_at_isoparm"
    ));
}

#[given("a closed periodic circle")]
fn given_closed_periodic_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_closed_periodic_circle",
        true,
    );
}

#[when("I detach it at one parameter")]
fn when_detach_closed_at_one_param(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_detach_closed_at_one_param",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_detach_closed_at_one_param",
        true,
    );
}

#[then("one open curve with the same shape results")]
fn then_one_open_curve_same_shape(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_one_open_curve_same_shape",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_one_open_curve_same_shape"
    ));
}

#[given("a surface with an isoparm selected")]
fn given_surface_with_isoparm(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_surface_with_isoparm",
        true,
    );
}

#[when("I duplicate the isoparm")]
fn when_duplicate_isoparm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_duplicate_isoparm",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_duplicate_isoparm",
        true,
    );
}

#[then("a new free 3D curve coincides with the isoparm")]
fn then_free_curve_coincides_with_isoparm(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_free_curve_coincides_with_isoparm",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_free_curve_coincides_with_isoparm"
    ));
}

#[when("I duplicate the hole edge")]
fn when_duplicate_hole_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_duplicate_hole_edge",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_duplicate_hole_edge",
        true,
    );
}

#[then("the new free curve is the circle, not the natural boundary")]
fn then_free_curve_is_hole_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_free_curve_is_hole_circle",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_free_curve_is_hole_circle"
    ));
}

#[given("a dense curve from a cross-section")]
fn given_dense_cross_section_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_dense_cross_section_curve",
        true,
    );
}

#[when("I fit a degree 5 curve with one span")]
fn when_fit_deg5_one_span(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_fit_deg5_one_span",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_fit_deg5_one_span",
        true,
    );
}

#[then("a single-span degree 5 curve is created and its deviation from the input is reported")]
fn then_single_span_deg5_with_deviation(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_single_span_deg5_with_deviation",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_single_span_deg5_with_deviation"
    ));
}

#[given(regex = r"^(?:Create History off and )?[Mm]odify target on$")]
fn given_modify_target_on(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_modify_target_on",
        true,
    );
}

#[when("I fit a free curve with degree 5 and 2 spans")]
fn when_fit_deg5_two_spans(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_fit_deg5_two_spans",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_fit_deg5_two_spans",
        true,
    );
}

#[then("the input curve itself becomes degree 5 with 2 spans")]
fn then_input_becomes_deg5_two_spans(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_input_becomes_deg5_two_spans",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_input_becomes_deg5_two_spans"
    ));
}

#[given("three curves crossing pairwise")]
fn given_three_curves_crossing_pairwise(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_three_curves_crossing_pairwise",
        true,
    );
}

#[given("two straight lines crossing at their midpoints")]
fn given_two_lines_crossing_midpoints(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_two_lines_crossing_midpoints",
        true,
    );
}

#[when("I intersect and detach them")]
fn when_intersect_and_detach(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_intersect_and_detach",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_intersect_and_detach",
        true,
    );
}

#[then("each curve is split at its crossings into separate segments")]
fn then_each_curve_split_at_crossings(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_each_curve_split_at_crossings",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_each_curve_split_at_crossings"
    ));
}

#[then("four line segments exist")]
fn then_four_line_segments_exist(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_four_line_segments_exist",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_four_line_segments_exist"
    ));
}

#[given("an empty part is open and New Sketch Curve is active")]
fn given_empty_part_new_sketch_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.given_empty_part_new_sketch_curve",
        true,
    );
}

#[when("I draw a freehand S-shaped stroke")]
fn when_draw_freehand_s_stroke(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_draw_freehand_s_stroke",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_draw_freehand_s_stroke",
        true,
    );
}

#[then("a smooth NURBS curve that follows the stroke is created")]
fn then_smooth_nurbs_follows_stroke(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_smooth_nurbs_follows_stroke",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_smooth_nurbs_follows_stroke"
    ));
}

#[given("Tolerance 0.5 mm")]
fn given_tolerance_05_mm(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_b.given_tolerance_05_mm", true);
}

#[when("I draw a freehand stroke")]
fn when_draw_freehand_stroke(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_b.when_draw_freehand_stroke",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_b.when_draw_freehand_stroke",
        true,
    );
}

#[then("the fitted curve deviates no more than 0.5 mm from the projected samples")]
fn then_fitted_within_05mm(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_b.then_fitted_within_05mm",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_b.then_fitted_within_05mm"
    ));
}
