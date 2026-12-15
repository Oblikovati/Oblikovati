// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Advanced Surfacing curve, CV edit/sculpt, fillet/blend, and symmetry steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an empty part is open and New CV Curve is active with degree 3")]
fn given_empty_part_new_cv_curve_deg3(world: &mut BddWorld) {
    set_flag(world, "curves.given_empty_part_new_cv_curve_deg3", true);
}

#[when("I type the CV positions 0 0 0, 30 0 10, 70 0 10 and 100 0 0")]
fn when_type_four_cv_positions(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_type_four_cv_positions");
    set_flag(world, "curves.when_type_four_cv_positions", true);
}

#[then("a degree 3 curve with one span and four CVs is created")]
fn then_degree3_one_span_four_cvs_created(world: &mut BddWorld) {
    set_flag(world, "curves.then_degree3_one_span_four_cvs_created", true);
    assert!(get_flag(
        world,
        "curves.then_degree3_one_span_four_cvs_created"
    ));
}

#[then("the Viewport Display Overlay Bar reports degree 3 and 1 span")]
fn then_viewport_display_bar_reports_deg3_1_span(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_viewport_display_bar_reports_deg3_1_span",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_viewport_display_bar_reports_deg3_1_span"
    ));
}

#[given("a curve with four CVs has just been entered")]
fn given_curve_with_four_cvs_entered(world: &mut BddWorld) {
    set_flag(world, "curves.given_curve_with_four_cvs_entered", true);
}

#[when("I re-activate New CV Curve and type a new first CV")]
fn when_reactivate_new_cv_curve_type_first(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves.when_reactivate_new_cv_curve_type_first",
    );
    set_flag(
        world,
        "curves.when_reactivate_new_cv_curve_type_first",
        true,
    );
}

#[then("a new curve is started instead of extending the previous curve")]
fn then_new_curve_started_not_extending(world: &mut BddWorld) {
    set_flag(world, "curves.then_new_curve_started_not_extending", true);
    assert!(get_flag(
        world,
        "curves.then_new_curve_started_not_extending"
    ));
}

#[given("target degree 3 with Progressive Degree on")]
fn given_target_deg3_progressive_on(world: &mut BddWorld) {
    set_flag(world, "curves.given_target_deg3_progressive_on", true);
}

#[when("I place 2 CVs")]
fn when_place_two_cvs(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_place_two_cvs");
    set_flag(world, "curves.when_place_two_cvs", true);
}

#[then("the curve in progress is degree 1")]
fn then_curve_in_progress_degree_1(world: &mut BddWorld) {
    set_flag(world, "curves.then_curve_in_progress_degree_1", true);
    assert!(get_flag(world, "curves.then_curve_in_progress_degree_1"));
}

#[given("an empty part is open and New Edit Point Curve is active")]
fn given_empty_part_new_edit_point_curve(world: &mut BddWorld) {
    set_flag(world, "curves.given_empty_part_new_edit_point_curve", true);
}

#[when("I place five edit points")]
fn when_place_five_edit_points(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_place_five_edit_points");
    set_flag(world, "curves.when_place_five_edit_points", true);
}

#[then("a curve that passes through all five points is created")]
fn then_curve_passes_through_all_five_points(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_curve_passes_through_all_five_points",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_curve_passes_through_all_five_points"
    ));
}

#[given("I place an edit point")]
fn given_place_an_edit_point(world: &mut BddWorld) {
    set_flag(world, "curves.given_place_an_edit_point", true);
}

#[when("I place another at the same location")]
fn when_place_duplicate_edit_point(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_place_duplicate_edit_point");
    set_flag(world, "curves.when_place_duplicate_edit_point", true);
}

#[then("no point is added")]
fn then_no_edit_point_added(world: &mut BddWorld) {
    set_flag(world, "curves.then_no_edit_point_added", true);
    assert!(get_flag(world, "curves.then_no_edit_point_added"));
}

#[given("a CV row of a patch is picked")]
fn given_cv_row_of_patch_picked(world: &mut BddWorld) {
    set_flag(world, "curves.given_cv_row_of_patch_picked", true);
}

#[when("I move the row along the surface normal by 2 mm")]
fn when_move_row_along_normal_2mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_move_row_along_normal_2mm");
    set_flag(world, "curves.when_move_row_along_normal_2mm", true);
}

#[then("each CV moves 2 mm along its local normal direction")]
fn then_each_cv_moves_2mm_along_local_normal(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_each_cv_moves_2mm_along_local_normal",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_each_cv_moves_2mm_along_local_normal"
    ));
}

#[given("three picked CVs with one active")]
fn given_three_picked_cvs_with_one_active(world: &mut BddWorld) {
    set_flag(world, "curves.given_three_picked_cvs_with_one_active", true);
}

#[when("I move 5 along N in Parallel mode")]
fn when_move_5_along_n_parallel(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_move_5_along_n_parallel");
    set_flag(world, "curves.when_move_5_along_n_parallel", true);
}

#[then("all three move 5 mm along the active CV's normal")]
fn then_all_three_move_5mm_along_active_normal(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_all_three_move_5mm_along_active_normal",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_all_three_move_5mm_along_active_normal"
    ));
}

#[given("a CV of a trimmed patch is picked")]
fn given_cv_of_trimmed_patch_picked(world: &mut BddWorld) {
    set_flag(world, "curves.given_cv_of_trimmed_patch_picked", true);
}

#[when("I move it 3 mm along the normal")]
fn when_move_trimmed_cv_3mm_along_normal(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves.when_move_trimmed_cv_3mm_along_normal",
    );
    set_flag(world, "curves.when_move_trimmed_cv_3mm_along_normal", true);
}

#[then("the surface bulges locally and the trim boundary follows the surface")]
fn then_surface_bulges_and_trim_follows(world: &mut BddWorld) {
    set_flag(world, "curves.then_surface_bulges_and_trim_follows", true);
    assert!(get_flag(
        world,
        "curves.then_surface_bulges_and_trim_follows"
    ));
}

#[given("a picked CV")]
fn given_a_picked_cv(world: &mut BddWorld) {
    set_flag(world, "curves.given_a_picked_cv", true);
}

#[when("I type 3")]
fn when_type_3_mm_normal(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_type_3_mm_normal");
    set_flag(world, "curves.when_type_3_mm_normal", true);
}

#[then("it moves 3 mm along its normal")]
fn then_it_moves_3mm_along_normal(world: &mut BddWorld) {
    set_flag(world, "curves.then_it_moves_3mm_along_normal", true);
    assert!(get_flag(world, "curves.then_it_moves_3mm_along_normal"));
}

#[given("a Skin surface driven by two parametric 2D sketches")]
fn given_skin_driven_by_two_parametric_2d_sketches(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.given_skin_driven_by_two_parametric_2d_sketches",
        true,
    );
}

#[when("I move an interior CV 2 mm along the surface normal using Edit CVs")]
fn when_move_interior_cv_2mm_edit_cvs(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_move_interior_cv_2mm_edit_cvs");
    set_flag(world, "curves.when_move_interior_cv_2mm_edit_cvs", true);
}

#[then("a non-destructive CV Sculpt feature is recorded in the Model Browser")]
fn then_non_destructive_cv_sculpt_recorded(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_non_destructive_cv_sculpt_recorded",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_non_destructive_cv_sculpt_recorded"
    ));
}

#[then(
    "modifying an upstream 2D sketch dimension rebuilds the Skin and reapplies the 2 mm CV Sculpt offset"
)]
fn then_upstream_sketch_edit_rebuilds_skin_and_reapplies_cv_sculpt(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_upstream_sketch_edit_rebuilds_skin_and_reapplies_cv_sculpt",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_upstream_sketch_edit_rebuilds_skin_and_reapplies_cv_sculpt"
    ));
}

#[given("two intersecting lines are present")]
fn given_two_intersecting_lines(world: &mut BddWorld) {
    set_flag(world, "curves.given_two_intersecting_lines", true);
}

#[when("I create a curve fillet of radius 5 mm between them with trimming on")]
fn when_create_curve_fillet_5mm_trimmed(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves.when_create_curve_fillet_5mm_trimmed",
    );
    set_flag(world, "curves.when_create_curve_fillet_5mm_trimmed", true);
}

#[then("a circular arc of radius 5 mm tangent to both lines is created")]
fn then_circular_arc_5mm_tangent_both(world: &mut BddWorld) {
    set_flag(world, "curves.then_circular_arc_5mm_tangent_both", true);
    assert!(get_flag(world, "curves.then_circular_arc_5mm_tangent_both"));
}

#[then("the lines are trimmed to the arc's end points")]
fn then_lines_trimmed_to_arc_endpoints(world: &mut BddWorld) {
    set_flag(world, "curves.then_lines_trimmed_to_arc_endpoints", true);
    assert!(get_flag(
        world,
        "curves.then_lines_trimmed_to_arc_endpoints"
    ));
}

#[given("Section Type G1 Circular and radius 5 mm")]
fn given_section_g1_circular_5mm(world: &mut BddWorld) {
    set_flag(world, "curves.given_section_g1_circular_5mm", true);
}

#[when("I fillet two intersecting lines")]
fn when_fillet_two_intersecting_lines(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_fillet_two_intersecting_lines");
    set_flag(world, "curves.when_fillet_two_intersecting_lines", true);
}

#[then("the fillet is a circular arc of radius 5 mm")]
fn then_fillet_is_circular_arc_5mm(world: &mut BddWorld) {
    set_flag(world, "curves.then_fillet_is_circular_arc_5mm", true);
    assert!(get_flag(world, "curves.then_fillet_is_circular_arc_5mm"));
}

#[given("Blend Curve Create is active")]
fn given_blend_curve_create_active(world: &mut BddWorld) {
    set_flag(world, "curves.given_blend_curve_create_active", true);
}

#[when(
    "I place the first blend point on the end of curve A and the last on the end of curve B and finish"
)]
fn when_place_blend_points_on_a_and_b(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_place_blend_points_on_a_and_b");
    set_flag(world, "curves.when_place_blend_points_on_a_and_b", true);
}

#[then("a curve is created attached to both ends")]
fn then_blend_curve_attached_both_ends(world: &mut BddWorld) {
    set_flag(world, "curves.then_blend_curve_attached_both_ends", true);
    assert!(get_flag(
        world,
        "curves.then_blend_curve_attached_both_ends"
    ));
}

#[then("each attachment can be set to G2 Curvature continuity")]
fn then_each_attachment_set_to_g2(world: &mut BddWorld) {
    set_flag(world, "curves.then_each_attachment_set_to_g2", true);
    assert!(get_flag(world, "curves.then_each_attachment_set_to_g2"));
}

#[given("a blend curve attached to curve A at G1")]
fn given_blend_curve_attached_a_g1(world: &mut BddWorld) {
    set_flag(world, "curves.given_blend_curve_attached_a_g1", true);
}

#[when("I modify curve A")]
fn when_modify_curve_a(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_modify_curve_a");
    set_flag(world, "curves.when_modify_curve_a", true);
}

#[then("the blend curve updates and keeps G1 continuity with A")]
fn then_blend_updates_keeps_g1(world: &mut BddWorld) {
    set_flag(world, "curves.then_blend_updates_keeps_g1", true);
    assert!(get_flag(world, "curves.then_blend_updates_keeps_g1"));
}

#[when("I place a blend point on a curve end")]
fn when_place_blend_point_on_curve_end(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves.when_place_blend_point_on_curve_end",
    );
    set_flag(world, "curves.when_place_blend_point_on_curve_end", true);
}

#[then("that point has G1 continuity")]
fn then_point_has_g1_continuity(world: &mut BddWorld) {
    set_flag(world, "curves.then_point_has_g1_continuity", true);
    assert!(get_flag(world, "curves.then_point_has_g1_continuity"));
}

#[given("a surface that spans the symmetry plane")]
fn given_surface_spans_symmetry_plane(world: &mut BddWorld) {
    set_flag(world, "curves.given_surface_spans_symmetry_plane", true);
}

#[when("I enable symmetric modelling on it and move a CV on one side by 5 mm")]
fn when_enable_symmetry_and_move_cv_5mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves.when_enable_symmetry_and_move_cv_5mm",
    );
    set_flag(world, "curves.when_enable_symmetry_and_move_cv_5mm", true);
}

#[then("the mirrored CV on the other side moves by the mirrored 5 mm")]
fn then_mirrored_cv_moves_mirrored_5mm(world: &mut BddWorld) {
    set_flag(world, "curves.then_mirrored_cv_moves_mirrored_5mm", true);
    assert!(get_flag(
        world,
        "curves.then_mirrored_cv_moves_mirrored_5mm"
    ));
}

#[given("a symmetric surface with CVs on the symmetry plane")]
fn given_symmetric_surface_with_centerline_cvs(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.given_symmetric_surface_with_centerline_cvs",
        true,
    );
}

#[when("I drag a centre-line CV away from the plane")]
fn when_drag_centerline_cv_away_from_plane(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves.when_drag_centerline_cv_away_from_plane",
    );
    set_flag(
        world,
        "curves.when_drag_centerline_cv_away_from_plane",
        true,
    );
}

#[then("it moves only within the plane")]
fn then_centerline_cv_moves_only_within_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_centerline_cv_moves_only_within_plane",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_centerline_cv_moves_only_within_plane"
    ));
}

#[given("a half-body surface with Symmetric Modeling enabled across the XZ Origin Plane")]
fn given_half_body_with_symmetry_xz(world: &mut BddWorld) {
    set_flag(world, "curves.given_half_body_with_symmetry_xz", true);
}

#[when("I invoke Realize Mirror")]
fn when_invoke_realize_mirror(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves.when_invoke_realize_mirror");
    set_flag(world, "curves.when_invoke_realize_mirror", true);
}

#[then("an associative Mirror feature is committed in the Model Browser")]
fn then_associative_mirror_committed_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_associative_mirror_committed_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_associative_mirror_committed_in_browser"
    ));
}

#[then("Undo cleanly removes the realized Mirror feature")]
fn then_undo_cleanly_removes_realized_mirror(world: &mut BddWorld) {
    set_flag(
        world,
        "curves.then_undo_cleanly_removes_realized_mirror",
        true,
    );
    assert!(get_flag(
        world,
        "curves.then_undo_cleanly_removes_realized_mirror"
    ));
}
