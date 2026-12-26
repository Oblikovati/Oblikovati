// SPDX-License-Identifier: GPL-2.0-only
//! Curvature and diagnostic shading steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_part_doc, ensure_surface_patch, set_diagnostic_shading, set_normal_debug,
    tap_named_key,
};
use crate::steps::expect;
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
fn then_cos_created_along_iso_gaussian(_world: &mut BddWorld) {
    expect::not_implemented(
        "curves-on-surface are created along lines of that constant Gaussian curvature",
    );
}

#[given("a sphere of radius 10 mm")]
fn given_sphere_radius_10mm(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I evaluate Gaussian curvature")]
fn when_evaluate_gaussian_curvature(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("it reads 0.01 per square millimetre everywhere")]
fn then_reads_001_per_sq_mm_everywhere(_world: &mut BddWorld) {
    expect::not_implemented("it reads 0.01 per square millimetre everywhere");
}

#[when("I enable zebra diagnostic shading on P1 and P2")]
fn when_enable_zebra_on_p1_p2(world: &mut BddWorld) {
    set_diagnostic_shading(world, "zebra");
}

#[then("stripes are displayed on both patches in the viewport")]
fn then_stripes_displayed_on_both_patches(_world: &mut BddWorld) {
    expect::not_implemented("stripes are displayed on both patches in the viewport");
}

#[then("the stripes break across the shared edge, indicating a tangent discontinuity")]
fn then_stripes_break_across_shared_edge(_world: &mut BddWorld) {
    expect::not_implemented(
        "the stripes break across the shared edge, indicating a tangent discontinuity",
    );
}

#[then("after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink")]
fn then_after_align_g2_stripes_pass_without_break_or_kink(_world: &mut BddWorld) {
    expect::not_implemented(
        "after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink",
    );
}

#[given("diagnostic shading is set to a Gaussian curvature map with a chosen range")]
fn given_gaussian_curvature_map_with_range(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[then("each surface point is coloured by its curvature value within that range")]
fn then_each_point_coloured_by_curvature(_world: &mut BddWorld) {
    expect::not_implemented(
        "each surface point is coloured by its curvature value within that range",
    );
}

#[then("a legend maps colours to curvature values")]
fn then_legend_maps_colours_to_curvature_values(_world: &mut BddWorld) {
    expect::not_implemented("a legend maps colours to curvature values");
}

#[given("a surface with flipped normals")]
fn given_surface_with_flipped_normals(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I shade by Orientation")]
fn when_shade_by_orientation(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then("its visible side is red")]
fn then_visible_side_is_red(_world: &mut BddWorld) {
    expect::not_implemented("its visible side is red");
}
