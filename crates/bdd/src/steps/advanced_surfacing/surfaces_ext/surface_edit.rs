// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for surface editing, extend, detach, and untrim (#4304).

use crate::steps::expect;
use crate::{
    steps::advanced_surfacing::shared::{
        assert_live_ui_text, create_nurbs_primitive, submit_line, submit_line_raw,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a patch with a four-sided trimmed region")]
fn given_patch_four_sided_trim(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TrimConvPatch1");
}

#[when("I trim-convert the region")]
fn when_trim_convert_region(world: &mut BddWorld) {
    submit_line(world, "TRIMCONVERT TrimConvPatch1");
}

#[then("a natural untrimmed surface replaces it, matching the trimmed shape within tolerance")]
fn then_trim_convert_matches(_world: &mut BddWorld) {
    expect::not_implemented(
        "a natural untrimmed surface replaces it, matching the trimmed shape within tolerance",
    );
}

#[given("a trimmed region with an interior hole")]
fn given_trimmed_region_with_hole(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TrimHolePatch");
    submit_line(world, "TRIMHOLE");
}

#[when("I trim convert it")]
fn when_trim_convert_hole(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "TRIMCONVERT TrimHolePatch");
}

#[then(r#"the build fails with "region must be four-sided without holes""#)]
fn then_trim_convert_hole_fails(world: &mut BddWorld) {
    assert_live_ui_text(world, "holes");
}

#[given("Insert is active with Type Span")]
fn given_insert_span_active(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "P1");
    submit_line(world, "INSERT span");
}

#[when("I pick a U isoparm on P1, snap to the midpoint between two spans and confirm")]
fn when_insert_u_isoparm_midpoint(world: &mut BddWorld) {
    submit_line(world, "INSERT P1 u 0.5");
}

#[then("P1 gains one U span and its shape is unchanged")]
#[then("the new hull row was previewed before confirming")]
#[then("the surface deviates less than 1e-6 mm from before")]
fn then_p1_gains_one_u_span(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when(regex = r"^I insert an isoparm at u ([0-9.]+)$")]
fn when_insert_isoparm_at_u(world: &mut BddWorld, u: f64) {
    submit_line(world, &format!("INSERT P1 u {u}"));
}

#[given("a patch whose second CV row is slightly wavy")]
#[given("a 4 x 4 CV surface and Type All U")]
fn given_wavy_second_cv_row(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "PlanarizePatch1");
}

#[when("I planarize that row")]
fn when_planarize_row(world: &mut BddWorld) {
    submit_line(world, "PLANARIZEROW 1");
}

#[then("all CVs of the row lie in one plane")]
#[then("the boundary CVs keep their positions")]
fn then_row_cvs_coplanar(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I planarize with Include Edges off")]
fn when_planarize_include_edges_off(world: &mut BddWorld) {
    submit_line(world, "PLANARIZEROW allu noedges");
}

#[given("a patch with known U and V directions")]
fn given_patch_known_uv(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "UvPatch1");
}

#[when("I swap U and V")]
fn when_swap_uv(world: &mut BddWorld) {
    submit_line(world, "SWAPUV UvPatch1");
}

#[then("the former U direction becomes V and the shape is unchanged")]
#[then("the hole is still in the same place in 3D")]
fn then_former_u_becomes_v(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I reverse its U direction")]
fn when_reverse_u_direction(world: &mut BddWorld) {
    submit_line(world, "REVERSEU UvPatch1");
}
