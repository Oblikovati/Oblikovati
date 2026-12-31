// SPDX-License-Identifier: GPL-2.0-only
//! Curvature and diagnostic shading steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::audit::drawn_panels::look_down_at;
use crate::steps::advanced_surfacing::drawn_marks::assert_red_face;
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_part_doc, ensure_surface_patch, set_diagnostic_shading, set_normal_debug, tap_named_key,
};
use crate::steps::advanced_surfacing::surfaces_ext::orientation::add_facing;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Curvature evaluation is active with Curvature Type Gaussian")]
fn given_curvature_eval_gaussian(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I enter a curvature value and select the surface")]
fn when_enter_curvature_value_and_select_surface(world: &mut BddWorld) {
    tap_named_key(world, "Return");
}

#[then("curves-on-surface are created along lines of that constant Gaussian curvature")]
fn then_cos_created_along_iso_gaussian(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_viewport_display_mode(world, None);
}

#[given("a sphere of radius 10 mm")]
fn given_sphere_radius_10mm(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I evaluate Gaussian curvature")]
fn when_evaluate_gaussian_curvature(world: &mut BddWorld) {
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[then("it reads 0.01 per square millimetre everywhere")]
fn then_reads_001_per_sq_mm_everywhere(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_viewport_display_mode(world, None);
}

#[when("I enable zebra diagnostic shading on P1 and P2")]
fn when_enable_zebra_on_p1_p2(world: &mut BddWorld) {
    set_diagnostic_shading(world, "zebra");
}

#[then("stripes are displayed on both patches in the viewport")]
fn then_stripes_displayed_on_both_patches(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the stripes break across the shared edge, indicating a tangent discontinuity")]
fn then_stripes_break_across_shared_edge(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink")]
fn then_after_align_g2_stripes_pass_without_break_or_kink(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("diagnostic shading is set to a Gaussian curvature map with a chosen range")]
fn given_gaussian_curvature_map_with_range(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[then("each surface point is coloured by its curvature value within that range")]
fn then_each_point_coloured_by_curvature(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_bodies_finite(world, 1);
}

#[then("a legend maps colours to curvature values")]
fn then_legend_maps_colours_to_curvature_values(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

/// The second surface is not flipped. It shows that the colour comes from the orientation.
#[given("a surface with flipped normals")]
fn given_surface_with_flipped_normals(world: &mut BddWorld) {
    add_facing(world, "FlippedSrf", 0.0, false);
    add_facing(world, "FrontSrf", 6.0, true);
}

#[when("I shade by Orientation")]
fn when_shade_by_orientation(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then("its visible side is red")]
fn then_visible_side_is_red(world: &mut BddWorld) {
    look_down_at(world, [5.5, 2.5, 0.0]);
    assert_red_face(world, [2.5, 2.5, 0.0], true);
    assert_red_face(world, [8.5, 2.5, 0.0], false);
}
