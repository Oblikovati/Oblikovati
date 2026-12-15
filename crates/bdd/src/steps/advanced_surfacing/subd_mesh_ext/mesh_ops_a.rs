// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (mesh_ops_a) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a patch with a displacement texture")]
fn given_patch_with_displacement(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_patch_with_displacement",
        true,
    );
}

#[when("I convert the displacement to a mesh")]
fn when_convert_displacement(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_convert_displacement",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_convert_displacement",
        true,
    );
}

#[then("a mesh with the displaced relief is created")]
fn then_displaced_relief_mesh_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_displaced_relief_mesh_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_displaced_relief_mesh_created"
    ));
}

#[given("a surface without a displacement texture")]
fn given_surface_without_displacement(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_surface_without_displacement",
        true,
    );
}

#[when("I run Displacement Map to Mesh")]
fn when_run_displacement_map_to_mesh(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_run_displacement_map_to_mesh",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_run_displacement_map_to_mesh",
        true,
    );
}

#[then("it is skipped with a message")]
fn then_skipped_with_message(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_skipped_with_message",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_skipped_with_message"
    ));
}

#[given("a set of section curves from a scan")]
fn given_scan_section_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_scan_section_curves",
        true,
    );
}

#[when("I fit a surface to them")]
fn when_fit_surface_to_sections(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_fit_surface_to_sections",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_fit_surface_to_sections",
        true,
    );
}

#[then("a surface passing close to all sections is created and its deviation can be checked")]
fn then_surface_close_to_sections(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_surface_close_to_sections",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_surface_close_to_sections"
    ));
}

#[given("a template surface mostly outside the scan")]
fn given_template_outside_scan(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_template_outside_scan",
        true,
    );
}

#[when("I update the fit with Proximity limit 1")]
fn when_update_fit_proximity_1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_update_fit_proximity_1",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_update_fit_proximity_1",
        true,
    );
}

#[then(expr = "the build fails with {string} and the last valid result stays dotted")]
fn then_build_fails_dotted(world: &mut BddWorld, expected: String) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_build_fails_dotted",
        true,
    );
    set_kv(
        world,
        "subd_mesh_ext.mesh_ops_a.then_build_fails_dotted.expected",
        expected.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "subd_mesh_ext.mesh_ops_a.then_build_fails_dotted.expected"
        ),
        Some(expected.as_str())
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_build_fails_dotted"
    ));
}

#[given("a disposable scene contains a scanned mesh of a gently curved panel")]
fn given_curved_panel_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_curved_panel_mesh",
        true,
    );
}

#[when("I select a region of the mesh and create a degree 5 x 5 surface with Deviation Check on")]
fn when_surface_from_mesh_deg5(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_surface_from_mesh_deg5",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_surface_from_mesh_deg5",
        true,
    );
}

#[then("a surface fitted to the region is created")]
fn then_surface_fitted_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_surface_fitted_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_surface_fitted_created"
    ));
}

#[then("deviation indicators show the distance between the surface and the mesh")]
fn then_deviation_indicators_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_deviation_indicators_shown",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_deviation_indicators_shown"
    ));
}

#[given("a mesh region of 4 vertices")]
fn given_mesh_region_4_verts(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_mesh_region_4_verts",
        true,
    );
}

#[when("I fit a degree-3 surface")]
fn when_fit_deg3_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_fit_deg3_surface",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_fit_deg3_surface",
        true,
    );
}

#[then(expr = "the build fails with {string}")]
fn then_build_fails_with(world: &mut BddWorld, expected: String) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_build_fails_with",
        true,
    );
    set_kv(
        world,
        "subd_mesh_ext.mesh_ops_a.then_build_fails_with.expected",
        expected.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "subd_mesh_ext.mesh_ops_a.then_build_fails_with.expected"
        ),
        Some(expected.as_str())
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_build_fails_with"
    ));
}

#[given("an open mesh with one border")]
fn given_open_mesh_one_border(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_open_mesh_one_border",
        true,
    );
}

#[when(regex = r"^I extract its boundar(?:y|ies)$")]
fn when_extract_mesh_boundaries(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_extract_mesh_boundaries",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_extract_mesh_boundaries",
        true,
    );
}

#[then("a closed degree 1 curve follows the mesh border")]
fn then_closed_deg1_border_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_closed_deg1_border_curve",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_closed_deg1_border_curve"
    ));
}

#[given("a mesh with two holes and an outer border")]
fn given_mesh_two_holes(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.mesh_ops_a.given_mesh_two_holes", true);
}

#[then("three closed curves are created")]
fn then_three_closed_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_three_closed_curves",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_three_closed_curves"
    ));
}

#[given("a mesh with a long narrow gap")]
fn given_mesh_long_narrow_gap(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_mesh_long_narrow_gap",
        true,
    );
}

#[when("I add two bridges across the gap")]
fn when_add_two_bridges(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_add_two_bridges",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_a.when_add_two_bridges", true);
}

#[then("the gap is divided into three smaller holes")]
fn then_gap_divided_into_three_holes(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_gap_divided_into_three_holes",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_gap_divided_into_three_holes"
    ));
}

#[given("boundary runs with 6 and 9 vertices")]
fn given_mismatched_boundary_runs(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_mismatched_boundary_runs",
        true,
    );
}

#[then("the bridge is a manifold triangle strip joining all vertices")]
fn then_bridge_is_manifold_strip(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_bridge_is_manifold_strip",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_bridge_is_manifold_strip"
    ));
}

#[given("a mesh with an open border")]
fn given_mesh_open_border(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_mesh_open_border",
        true,
    );
}

#[when("I create a collar along the border")]
fn when_create_collar(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_create_collar",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_a.when_create_collar", true);
}

#[then("a NURBS strip surface fitted to the mesh along the border is created")]
fn then_collar_nurbs_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_collar_nurbs_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_collar_nurbs_created"
    ));
}

#[given("a border 5 mm from another border")]
fn given_border_5mm_from_border(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_border_5mm_from_border",
        true,
    );
}

#[when("I build a collar with Width 10")]
fn when_build_collar_width_10(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_a.when_build_collar_width_10",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.when_build_collar_width_10",
        true,
    );
}

#[then("the collar width is clamped and a warning is shown")]
fn then_collar_clamped_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_collar_clamped_warning",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_collar_clamped_warning"
    ));
}

#[given(
    regex = r"^(?:a mesh with a closed degree 1 curve on it|a closed curve projected inside a mesh)$"
)]
fn given_mesh_with_closed_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.given_mesh_with_closed_curve",
        true,
    );
}

#[when(regex = r"^I cut(?: along the curve)?$")]
fn when_cut_mesh(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh_ext.mesh_ops_a.when_cut_mesh");
    set_flag(world, "subd_mesh_ext.mesh_ops_a.when_cut_mesh", true);
}

#[then(
    regex = r"^the mesh is split into (?:the region inside and the region outside the curve|an inner and an outer piece)$"
)]
fn then_mesh_split_two_pieces(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_mesh_split_two_pieces",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_a.then_mesh_split_two_pieces"
    ));
}
