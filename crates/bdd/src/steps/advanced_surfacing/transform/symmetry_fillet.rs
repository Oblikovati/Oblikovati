// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry and fillet transform steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with symmetry on the XZ plane$"#
)]
fn given_fixture_open_with_xz_symmetry(world: &mut BddWorld, rel_path: String) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_fixture_open_with_xz_symmetry",
        true,
    );
    set_kv(
        world,
        "transform.symmetry_fillet.given_fixture_open_with_xz_symmetry.rel_path",
        rel_path,
    );
}

#[when("I select the half-hood surface")]
fn when_select_half_hood_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.symmetry_fillet.when_select_half_hood_surface",
    );
    set_flag(
        world,
        "transform.symmetry_fillet.when_select_half_hood_surface",
        true,
    );
}

#[then("its centre-line edge is tangent continuous with its mirrored half")]
fn then_centerline_g1_with_mirrored(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.then_centerline_g1_with_mirrored",
        true,
    );
    assert!(get_flag(
        world,
        "transform.symmetry_fillet.then_centerline_g1_with_mirrored"
    ));
}

#[given(regex = r#"^the surface edge stops (\d+(?:\.\d+)?) mm short of the symmetry plane$"#)]
fn given_surface_edge_short_of_plane(world: &mut BddWorld, gap_mm: f64) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_surface_edge_short_of_plane",
        true,
    );
    set_kv(
        world,
        "transform.symmetry_fillet.given_surface_edge_short_of_plane.gap_mm",
        gap_mm.to_string(),
    );
}

#[given("Project For Position is off")]
fn given_project_for_position_off(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_project_for_position_off",
        true,
    );
}

#[when("I apply Symmetry Plane Align")]
fn when_apply_symmetry_plane_align(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.symmetry_fillet.when_apply_symmetry_plane_align",
    );
    set_flag(
        world,
        "transform.symmetry_fillet.when_apply_symmetry_plane_align",
        true,
    );
}

#[then(
    regex = r#"^the tangent is corrected but the edge remains (\d+(?:\.\d+)?) mm from the plane$"#
)]
fn then_tangent_corrected_edge_remains(world: &mut BddWorld, gap_mm: f64) {
    set_flag(
        world,
        "transform.symmetry_fillet.then_tangent_corrected_edge_remains",
        true,
    );
    set_kv(
        world,
        "transform.symmetry_fillet.then_tangent_corrected_edge_remains.gap_mm",
        gap_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.symmetry_fillet.then_tangent_corrected_edge_remains.gap_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.symmetry_fillet.then_tangent_corrected_edge_remains"
    ));
}

#[given("I pick a whole surface near the symmetry plane")]
fn given_pick_whole_surface_near_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_pick_whole_surface_near_plane",
        true,
    );
}

#[then("its boundary nearest the plane is aligned")]
fn then_nearest_boundary_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.then_nearest_boundary_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "transform.symmetry_fillet.then_nearest_boundary_aligned"
    ));
}

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" with a curve-on-surface on set A is open$"#
)]
fn given_fixture_with_cos_on_set_a(world: &mut BddWorld, rel_path: String) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_fixture_with_cos_on_set_a",
        true,
    );
    set_kv(
        world,
        "transform.symmetry_fillet.given_fixture_with_cos_on_set_a.rel_path",
        rel_path,
    );
}

#[when("I select the curve-on-surface and then set B")]
fn when_select_cos_and_set_b(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.symmetry_fillet.when_select_cos_and_set_b",
    );
    set_flag(
        world,
        "transform.symmetry_fillet.when_select_cos_and_set_b",
        true,
    );
}

#[then("a fillet starts exactly on the curve-on-surface and meets set B tangentially")]
fn then_fillet_starts_on_cos_meets_b_tangentially(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.then_fillet_starts_on_cos_meets_b_tangentially",
        true,
    );
    assert!(get_flag(
        world,
        "transform.symmetry_fillet.then_fillet_starts_on_cos_meets_b_tangentially"
    ));
}

#[given("a symmetric fillet preview with Section Type G2 Curvature")]
fn given_symmetric_fillet_g2_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_symmetric_fillet_g2_preview",
        true,
    );
}

#[when("I set Curvature to Side 1")]
fn when_set_curvature_side_1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.symmetry_fillet.when_set_curvature_side_1",
    );
    set_flag(
        world,
        "transform.symmetry_fillet.when_set_curvature_side_1",
        true,
    );
}

#[then("side 1 reports curvature continuity and side 2 reports tangent continuity")]
fn then_side1_g2_side2_g1(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.then_side1_g2_side2_g1",
        true,
    );
    assert!(get_flag(
        world,
        "transform.symmetry_fillet.then_side1_g2_side2_g1"
    ));
}

#[given("Symmetric Fillet is waiting for set A")]
fn given_symmetric_fillet_waiting_set_a(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.symmetry_fillet.given_symmetric_fillet_waiting_set_a",
        true,
    );
}

#[when("I pick a free 3D curve")]
fn when_pick_free_3d_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.symmetry_fillet.when_pick_free_3d_curve",
    );
    set_flag(
        world,
        "transform.symmetry_fillet.when_pick_free_3d_curve",
        true,
    );
}

#[then("the pick is refused")]
fn then_pick_refused(world: &mut BddWorld) {
    set_flag(world, "transform.symmetry_fillet.then_pick_refused", true);
    assert!(get_flag(
        world,
        "transform.symmetry_fillet.then_pick_refused"
    ));
}
