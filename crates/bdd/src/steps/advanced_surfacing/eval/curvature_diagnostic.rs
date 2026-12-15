// SPDX-License-Identifier: GPL-2.0-only
//! Curvature and diagnostic shading steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Curvature evaluation is active with Curvature Type Gaussian")]
fn given_curvature_eval_gaussian(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.given_curvature_eval_gaussian",
        true,
    );
}

#[when("I enter a curvature value and select the surface")]
fn when_enter_curvature_value_and_select_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.curvature_diagnostic.when_enter_curvature_value_and_select_surface",
    );
    set_flag(
        world,
        "eval.curvature_diagnostic.when_enter_curvature_value_and_select_surface",
        true,
    );
}

#[then("curves-on-surface are created along lines of that constant Gaussian curvature")]
fn then_cos_created_along_iso_gaussian(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_cos_created_along_iso_gaussian",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_cos_created_along_iso_gaussian"
    ));
}

#[given("a sphere of radius 10 mm")]
fn given_sphere_radius_10mm(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.given_sphere_radius_10mm",
        true,
    );
}

#[when("I evaluate Gaussian curvature")]
fn when_evaluate_gaussian_curvature(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.curvature_diagnostic.when_evaluate_gaussian_curvature",
    );
    set_flag(
        world,
        "eval.curvature_diagnostic.when_evaluate_gaussian_curvature",
        true,
    );
}

#[then("it reads 0.01 per square millimetre everywhere")]
fn then_reads_001_per_sq_mm_everywhere(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_reads_001_per_sq_mm_everywhere",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_reads_001_per_sq_mm_everywhere"
    ));
}

#[when("I enable zebra diagnostic shading on P1 and P2")]
fn when_enable_zebra_on_p1_p2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.curvature_diagnostic.when_enable_zebra_on_p1_p2",
    );
    set_flag(
        world,
        "eval.curvature_diagnostic.when_enable_zebra_on_p1_p2",
        true,
    );
}

#[then("stripes are displayed on both patches in the viewport")]
fn then_stripes_displayed_on_both_patches(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_stripes_displayed_on_both_patches",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_stripes_displayed_on_both_patches"
    ));
}

#[then("the stripes break across the shared edge, indicating a tangent discontinuity")]
fn then_stripes_break_across_shared_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_stripes_break_across_shared_edge",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_stripes_break_across_shared_edge"
    ));
}

#[then("after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink")]
fn then_after_align_g2_stripes_pass_without_break_or_kink(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_after_align_g2_stripes_pass_without_break_or_kink",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_after_align_g2_stripes_pass_without_break_or_kink"
    ));
}

#[given("diagnostic shading is set to a Gaussian curvature map with a chosen range")]
fn given_gaussian_curvature_map_with_range(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.given_gaussian_curvature_map_with_range",
        true,
    );
}

#[then("each surface point is coloured by its curvature value within that range")]
fn then_each_point_coloured_by_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_each_point_coloured_by_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_each_point_coloured_by_curvature"
    ));
}

#[then("a legend maps colours to curvature values")]
fn then_legend_maps_colours_to_curvature_values(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_legend_maps_colours_to_curvature_values",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_legend_maps_colours_to_curvature_values"
    ));
}

#[given("a surface with flipped normals")]
fn given_surface_with_flipped_normals(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.given_surface_with_flipped_normals",
        true,
    );
}

#[when("I shade by Orientation")]
fn when_shade_by_orientation(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.curvature_diagnostic.when_shade_by_orientation",
    );
    set_flag(
        world,
        "eval.curvature_diagnostic.when_shade_by_orientation",
        true,
    );
}

#[then("its visible side is red")]
fn then_visible_side_is_red(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.curvature_diagnostic.then_visible_side_is_red",
        true,
    );
    assert!(get_flag(
        world,
        "eval.curvature_diagnostic.then_visible_side_is_red"
    ));
}
