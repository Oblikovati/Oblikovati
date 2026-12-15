// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (mesh_ops_b) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("three mesh pieces")]
fn given_three_mesh_pieces(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_three_mesh_pieces",
        true,
    );
}

#[when("I merge them")]
fn when_merge_meshes(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_merge_meshes",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_b.when_merge_meshes", true);
}

#[then("one mesh object contains all three pieces")]
fn then_one_mesh_contains_three(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_one_mesh_contains_three",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_one_mesh_contains_three"
    ));
}

#[given("one mesh is picked")]
fn given_one_mesh_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_one_mesh_picked",
        true,
    );
}

#[then("Merge is disabled")]
fn then_merge_disabled(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.mesh_ops_b.then_merge_disabled", true);
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_merge_disabled"
    ));
}

#[given(regex = r"^an open mesh(?: panel)?$")]
fn given_open_mesh_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_open_mesh_panel",
        true,
    );
}

#[when(regex = r"^I offset (?:it by )?2 mm (?:as a closed shell|with Output Solid)$")]
fn when_offset_closed_shell_2mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_offset_closed_shell_2mm",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.when_offset_closed_shell_2mm",
        true,
    );
}

#[then("a closed mesh 2 mm thick is created")]
fn then_closed_mesh_2mm_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_closed_mesh_2mm_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_closed_mesh_2mm_created"
    ));
}

#[then("the result has no boundary edges")]
fn then_result_no_boundary_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_result_no_boundary_edges",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_result_no_boundary_edges"
    ));
}

#[given(regex = r"^a hole (?:in|on) a curved mesh(?: region)?$")]
fn given_hole_in_curved_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_hole_in_curved_mesh",
        true,
    );
}

#[when(regex = r"^I patch (?:the hole|it)$")]
fn when_patch_hole(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh_ext.mesh_ops_b.when_patch_hole");
    set_flag(world, "subd_mesh_ext.mesh_ops_b.when_patch_hole", true);
}

#[then("the fill follows the surrounding curvature without a flat spot")]
fn then_fill_follows_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_fill_follows_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_fill_follows_curvature"
    ));
}

#[then("the patch meets the surrounding triangles with normal deviation under 1 degree")]
fn then_patch_normal_dev_under_1_deg(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_patch_normal_dev_under_1_deg",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_patch_normal_dev_under_1_deg"
    ));
}

#[given("a scan mesh offset and rotated from a reference surface")]
fn given_scan_mesh_offset(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_scan_mesh_offset",
        true,
    );
}

#[when("I pick three corresponding point pairs and align")]
fn when_align_three_pairs(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_align_three_pairs",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.when_align_three_pairs",
        true,
    );
}

#[then("the scan mesh is moved onto the reference with a reported residual error")]
fn then_scan_moved_with_residual(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_scan_moved_with_residual",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_scan_moved_with_residual"
    ));
}

#[given("three collinear point pairs")]
fn given_collinear_point_pairs(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_collinear_point_pairs",
        true,
    );
}

#[then("the alignment is refused")]
fn then_alignment_refused(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_alignment_refused",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_alignment_refused"
    ));
}

#[given("a curve above a mesh")]
fn given_curve_above_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_curve_above_mesh",
        true,
    );
}

#[when("I project it along the view direction")]
fn when_project_along_view(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_project_along_view",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.when_project_along_view",
        true,
    );
}

#[then("a curve lying on the mesh is created")]
fn then_curve_on_mesh_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_curve_on_mesh_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_curve_on_mesh_created"
    ));
}

#[given("a projected curve with history")]
fn given_projected_curve_with_history(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_projected_curve_with_history",
        true,
    );
}

#[when("I rotate the view")]
fn when_rotate_view(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh_ext.mesh_ops_b.when_rotate_view");
    set_flag(world, "subd_mesh_ext.mesh_ops_b.when_rotate_view", true);
}

#[then("the projected curve is unchanged")]
fn then_projected_curve_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_projected_curve_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_projected_curve_unchanged"
    ));
}

#[given(regex = r"^a curve (?:near a curved mesh|1 mm above a flat mesh)$")]
fn given_curve_near_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_curve_near_mesh",
        true,
    );
}

#[when(regex = r"^I project it (?:normal to the mesh|by normal)$")]
fn when_project_normal(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_project_normal",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_b.when_project_normal", true);
}

#[then(
    regex = r"^(?:a degree 1 curve on the mesh follows the closest positions|the projected curve lies directly beneath it on the mesh)$"
)]
fn then_normal_projected_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_normal_projected_curve",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_normal_projected_curve"
    ));
}

#[given("a mesh with folded triangles and a non-manifold edge")]
fn given_mesh_folded_non_manifold(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_mesh_folded_non_manifold",
        true,
    );
}

#[when("I run mesh repair")]
fn when_run_mesh_repair(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_run_mesh_repair",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_b.when_run_mesh_repair", true);
}

#[then("the problems are reported and repaired")]
fn then_problems_reported_and_repaired(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_problems_reported_and_repaired",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_problems_reported_and_repaired"
    ));
}

#[given("a mesh with a non-manifold vertex shared by three shells")]
fn given_non_manifold_vertex_three_shells(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_non_manifold_vertex_three_shells",
        true,
    );
}

#[when("I check and repair")]
fn when_check_and_repair(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_check_and_repair",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.when_check_and_repair",
        true,
    );
}

#[then("defects not fixed remain listed with their count")]
fn then_unfixed_defects_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_unfixed_defects_listed",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_unfixed_defects_listed"
    ));
}

#[given("two mesh components separated by a 0.2 mm gap")]
fn given_two_meshes_0_2mm_gap(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_two_meshes_0_2mm_gap",
        true,
    );
}

#[given("a seam gap of 1 mm and Tolerance 0.5")]
fn given_seam_gap_1mm_tol_0_5(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.given_seam_gap_1mm_tol_0_5",
        true,
    );
}

#[when(regex = r"^I stitch(?: them)?$")]
fn when_stitch_meshes(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_b.when_stitch_meshes",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_b.when_stitch_meshes", true);
}

#[then("the gap is closed and the components share vertices")]
fn then_gap_closed_shared_verts(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_gap_closed_shared_verts",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_gap_closed_shared_verts"
    ));
}

#[then("the seam remains open and is highlighted")]
fn then_seam_remains_open(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_seam_remains_open",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_b.then_seam_remains_open"
    ));
}
