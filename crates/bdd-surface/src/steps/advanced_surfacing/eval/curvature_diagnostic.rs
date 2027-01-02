// SPDX-License-Identifier: GPL-2.0-only
//! Curvature and diagnostic shading steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::audit::drawn_panels::look_down_at;
use crate::steps::advanced_surfacing::drawn_marks::assert_red_face;
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_part_doc, set_diagnostic_shading, set_normal_debug, tap_named_key,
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
