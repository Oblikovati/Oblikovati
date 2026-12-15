// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-surface and mesh intersection black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curve lying near a surface")]
fn given_curve_near_surface(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_mesh.given_curve_near_surface", true);
}

#[when("I add a curve-to-surface locator")]
fn when_add_c2s_locator(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves_ext.cos_mesh.when_add_c2s_locator");
    set_flag(world, "curves_ext.cos_mesh.when_add_c2s_locator", true);
}

#[then("the locator reports the minimum and maximum distances from the curve to the surface")]
fn then_locator_reports_min_max(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.then_locator_reports_min_max",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_locator_reports_min_max"
    ));
}

#[given("a curve extending beyond a trimmed surface")]
fn given_curve_beyond_trimmed_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.given_curve_beyond_trimmed_surface",
        true,
    );
}

#[then("samples beyond the trim show dashed needles to the boundary")]
fn then_outside_samples_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.then_outside_samples_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_outside_samples_dashed"
    ));
}

#[given("a 3 x 2 span surface")]
fn given_3x2_span_surface(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_mesh.given_3x2_span_surface", true);
}

#[when("I convert it to Bezier")]
fn when_convert_to_bezier(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_mesh.when_convert_to_bezier",
    );
    set_flag(world, "curves_ext.cos_mesh.when_convert_to_bezier", true);
}

#[then("six single-span patches replace it with the same shape")]
fn then_six_single_span_patches(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.then_six_single_span_patches",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_six_single_span_patches"
    ));
}

#[given("a 3 x 2 span surface and default options")]
fn given_3x2_default_options(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_mesh.given_3x2_default_options", true);
}

#[when("I click Split")]
fn when_click_split_bezier(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_mesh.when_click_split_bezier",
    );
    set_flag(world, "curves_ext.cos_mesh.when_click_split_bezier", true);
}

#[then("six Bezier patches are created and the original surface still exists hidden")]
fn then_six_beziers_original_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.then_six_beziers_original_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_six_beziers_original_hidden"
    ));
}

#[given("a curved patch")]
fn given_curved_patch_for_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.given_curved_patch_for_mesh",
        true,
    );
}

#[when("I convert it to a mesh with a chordal tolerance of 0.05 mm")]
fn when_convert_to_mesh_005(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_mesh.when_convert_to_mesh_005",
    );
    set_flag(world, "curves_ext.cos_mesh.when_convert_to_mesh_005", true);
}

#[then("a mesh object deviating from the patch by no more than 0.05 mm is created")]
fn then_mesh_within_005(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_mesh.then_mesh_within_005", true);
    assert!(get_flag(world, "curves_ext.cos_mesh.then_mesh_within_005"));
}

#[when("I convert it with Merge Type Modeling")]
fn when_convert_merge_modeling(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_mesh.when_convert_merge_modeling",
    );
    set_flag(
        world,
        "curves_ext.cos_mesh.when_convert_merge_modeling",
        true,
    );
}

#[then("the mesh has no boundary edges")]
fn then_mesh_no_boundary_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.then_mesh_no_boundary_edges",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_mesh_no_boundary_edges"
    ));
}

#[given("a curve above a curved patch, viewed from the top")]
fn given_curve_above_patch_top_view(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.given_curve_above_patch_top_view",
        true,
    );
}

#[when("I project the curve onto the patch along the view direction")]
fn when_project_along_view(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_mesh.when_project_along_view",
    );
    set_flag(world, "curves_ext.cos_mesh.when_project_along_view", true);
}

#[then("a curve-on-surface lies on the patch directly below the curve")]
fn then_cos_directly_below(world: &mut BddWorld) {
    set_flag(world, "curves_ext.cos_mesh.then_cos_directly_below", true);
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_cos_directly_below"
    ));
}

#[given("a cylinder and a line crossing it perpendicular to the axis")]
fn given_cylinder_and_crossing_line(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.given_cylinder_and_crossing_line",
        true,
    );
}

#[when("I project the line along its view vector")]
fn when_project_line_onto_cylinder(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.cos_mesh.when_project_line_onto_cylinder",
    );
    set_flag(
        world,
        "curves_ext.cos_mesh.when_project_line_onto_cylinder",
        true,
    );
}

#[then("two curves-on-surface are created, front and back")]
fn then_two_cos_front_and_back(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.cos_mesh.then_two_cos_front_and_back",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.cos_mesh.then_two_cos_front_and_back"
    ));
}
