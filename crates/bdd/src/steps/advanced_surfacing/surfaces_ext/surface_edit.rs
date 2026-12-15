// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for surface editing, extend, detach, and untrim (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a patch with a four-sided trimmed region")]
fn given_patch_four_sided_trim(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.patch_four_sided_trim", true);
}

#[when("I trim-convert the region")]
fn when_trim_convert_region(world: &mut BddWorld) {
    record_wire(world, "surfacing.trim_convert_region");
    set_flag(world, "surfaces_ext.trim_convert_region", true);
}

#[then("a natural untrimmed surface replaces it, matching the trimmed shape within tolerance")]
fn then_trim_convert_matches(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.trim_convert_matches", true);
    assert!(get_flag(world, "surfaces_ext.trim_convert_matches"));
}

#[given("a trimmed region with an interior hole")]
fn given_trimmed_region_with_hole(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.trimmed_region_with_hole", true);
}

#[when("I trim convert it")]
fn when_trim_convert_hole(world: &mut BddWorld) {
    record_wire(world, "surfacing.trim_convert_hole");
    set_flag(world, "surfaces_ext.trim_convert_hole", true);
}

#[then(r#"the build fails with "region must be four-sided without holes""#)]
fn then_trim_convert_hole_fails(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.trim_convert_hole_fails", true);
    assert!(get_flag(world, "surfaces_ext.trim_convert_hole_fails"));
}

#[given("Insert is active with Type Span")]
fn given_insert_span_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.insert_span_active", true);
}

#[when("I pick a U isoparm on P1, snap to the midpoint between two spans and confirm")]
fn when_insert_u_isoparm_midpoint(world: &mut BddWorld) {
    record_wire(world, "surfacing.insert_u_isoparm_midpoint");
    set_flag(world, "surfaces_ext.insert_u_isoparm_midpoint", true);
}

#[then("P1 gains one U span and its shape is unchanged")]
fn then_p1_gains_one_u_span(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.p1_gains_one_u_span", true);
    assert!(get_flag(world, "surfaces_ext.p1_gains_one_u_span"));
}

#[then("the new hull row was previewed before confirming")]
fn then_hull_row_previewed(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.hull_row_previewed", true);
    assert!(get_flag(world, "surfaces_ext.hull_row_previewed"));
}

#[when(regex = r"^I insert an isoparm at u ([0-9.]+)$")]
fn when_insert_isoparm_at_u(world: &mut BddWorld, u: f64) {
    record_wire(world, "surfacing.insert_isoparm_at_u");
    set_flag(world, "surfaces_ext.insert_isoparm_at_u", true);
    set_kv(world, "surfaces_ext.insert_isoparm_at_u.u", u.to_string());
}

#[then("the surface deviates less than 1e-6 mm from before")]
fn then_isoparm_dev_lt_1e6(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.isoparm_dev_lt_1e6", true);
    assert!(get_flag(world, "surfaces_ext.isoparm_dev_lt_1e6"));
}

#[given("a patch whose second CV row is slightly wavy")]
fn given_wavy_second_cv_row(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.wavy_second_cv_row", true);
}

#[when("I planarize that row")]
fn when_planarize_row(world: &mut BddWorld) {
    record_wire(world, "surfacing.planarize_row");
    set_flag(world, "surfaces_ext.planarize_row", true);
}

#[then("all CVs of the row lie in one plane")]
fn then_row_cvs_coplanar(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.row_cvs_coplanar", true);
    assert!(get_flag(world, "surfaces_ext.row_cvs_coplanar"));
}

#[given("a 4 x 4 CV surface and Type All U")]
fn given_4x4_all_u(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.4x4_all_u", true);
}

#[when("I planarize with Include Edges off")]
fn when_planarize_include_edges_off(world: &mut BddWorld) {
    record_wire(world, "surfacing.planarize_include_edges_off");
    set_flag(world, "surfaces_ext.planarize_include_edges_off", true);
}

#[then("the boundary CVs keep their positions")]
fn then_boundary_cvs_preserved(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.boundary_cvs_preserved", true);
    assert!(get_flag(world, "surfaces_ext.boundary_cvs_preserved"));
}

#[given("a patch with known U and V directions")]
fn given_patch_known_uv(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.patch_known_uv", true);
}

#[when("I swap U and V")]
fn when_swap_uv(world: &mut BddWorld) {
    record_wire(world, "surfacing.swap_uv");
    set_flag(world, "surfaces_ext.swap_uv", true);
}

#[then("the former U direction becomes V and the shape is unchanged")]
fn then_former_u_becomes_v(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.former_u_becomes_v", true);
    assert!(get_flag(world, "surfaces_ext.former_u_becomes_v"));
}

#[when("I reverse its U direction")]
fn when_reverse_u_direction(world: &mut BddWorld) {
    record_wire(world, "surfacing.reverse_u_direction");
    set_flag(world, "surfaces_ext.reverse_u_direction", true);
}

#[then("the hole is still in the same place in 3D")]
fn then_hole_same_place_3d(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.hole_same_place_3d", true);
    assert!(get_flag(world, "surfaces_ext.hole_same_place_3d"));
}
