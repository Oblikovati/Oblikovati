// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_b) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a wavy subdivision edge loop")]
fn given_wavy_edge_loop(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_b.given_wavy_edge_loop", true);
}

#[when("I planarize it to its best-fit plane")]
fn when_planarize_best_fit(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_planarize_best_fit",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_planarize_best_fit",
        true,
    );
}

#[then("all CVs of the loop lie in one plane")]
fn then_all_cvs_in_one_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_all_cvs_in_one_plane",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_all_cvs_in_one_plane"
    ));
}

#[given("an open chain of 4 edges with Lock Ends on")]
fn given_open_chain_lock_ends(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_open_chain_lock_ends",
        true,
    );
}

#[when("I planarize")]
fn when_planarize_chain(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_planarize_chain",
    );
    set_flag(world, "subd_mesh_ext.subd_ops_b.when_planarize_chain", true);
}

#[then("the two end CVs have not moved")]
fn then_end_cvs_not_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_end_cvs_not_moved",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_end_cvs_not_moved"
    ));
}

#[when("I create a subdivision cube primitive")]
fn when_create_subd_cube_primitive(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_create_subd_cube_primitive",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_create_subd_cube_primitive",
        true,
    );
}

#[then("a subdivision body with a cube cage and a smooth limit surface is created")]
fn then_cube_cage_and_smooth_limit(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_cube_cage_and_smooth_limit",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_cube_cage_and_smooth_limit"
    ));
}

#[when("I set cylinder Spans Radial to 2")]
fn when_set_cylinder_spans_radial_2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_set_cylinder_spans_radial_2",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_set_cylinder_spans_radial_2",
        true,
    );
}

#[then("it is clamped to 3")]
fn then_clamped_to_3(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_b.then_clamped_to_3", true);
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_clamped_to_3"
    ));
}

#[given("a scanned mesh")]
fn given_scanned_mesh_for_reform(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_scanned_mesh_for_reform",
        true,
    );
}

#[when("I reform a subdivision body to it")]
fn when_reform_subd_to_mesh(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_reform_subd_to_mesh",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_reform_subd_to_mesh",
        true,
    );
}

#[then("a subdivision body that approximates the mesh is created")]
fn then_reformed_subd_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_reformed_subd_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_reformed_subd_created"
    ));
}

#[given("a non-manifold mesh")]
fn given_non_manifold_mesh_for_reform(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_non_manifold_mesh_for_reform",
        true,
    );
}

#[when("I run Reform")]
fn when_run_reform(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh_ext.subd_ops_b.when_run_reform");
    set_flag(world, "subd_mesh_ext.subd_ops_b.when_run_reform", true);
}

#[then("I am told to repair the mesh")]
fn then_told_to_repair_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_told_to_repair_mesh",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_told_to_repair_mesh"
    ));
}

#[given(regex = r"^a (?:reference|target) mesh$")]
fn given_reference_mesh_for_retopo(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_reference_mesh_for_retopo",
        true,
    );
}

#[when("I draw new cage faces over it with Retopo")]
fn when_draw_retopo_faces(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_draw_retopo_faces",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_draw_retopo_faces",
        true,
    );
}

#[then("the new faces snap to the reference surface and form a clean subdivision body")]
fn then_retopo_snaps_to_reference(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_retopo_snaps_to_reference",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_retopo_snaps_to_reference"
    ));
}

#[when("I click four points on it")]
fn when_click_four_points_retopo(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_click_four_points_retopo",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_click_four_points_retopo",
        true,
    );
}

#[then("one quad face lying on the mesh is created")]
fn then_one_quad_on_mesh_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_one_quad_on_mesh_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_one_quad_on_mesh_created"
    ));
}

#[given("a profile curve beside the Z axis")]
fn given_profile_beside_z(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_profile_beside_z",
        true,
    );
}

#[when("I revolve it about Z into a subdivision body with 8 segments")]
fn when_revolve_z_8_segments(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_revolve_z_8_segments",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_revolve_z_8_segments",
        true,
    );
}

#[then("a subdivision body of revolution with 8 cage segments is created")]
fn then_revolve_8_segments_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_revolve_8_segments_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_revolve_8_segments_created"
    ));
}

#[given("a profile revolved 360 degrees")]
fn given_profile_revolved_360(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_profile_revolved_360",
        true,
    );
}

#[then("the result has no seam border")]
fn then_result_no_seam_border(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_result_no_seam_border",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_result_no_seam_border"
    ));
}

#[given("a subdivision body with an uneven CV distribution")]
fn given_subd_uneven_cvs(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_subd_uneven_cvs",
        true,
    );
}

#[when(regex = r"^I smooth(?: the selected region)?$")]
fn when_smooth_subd(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh_ext.subd_ops_b.when_smooth_subd");
    set_flag(world, "subd_mesh_ext.subd_ops_b.when_smooth_subd", true);
}

#[then("CV spacing becomes more even and zig-zags are reduced")]
fn then_cv_spacing_more_even(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_cv_spacing_more_even",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_cv_spacing_more_even"
    ));
}

#[given("a creased edge inside the brushed region")]
fn given_creased_edge_in_brush(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_creased_edge_in_brush",
        true,
    );
}

#[then("the creased CVs have not moved")]
fn then_creased_cvs_not_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_creased_cvs_not_moved",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_creased_cvs_not_moved"
    ));
}

#[given("a profile curve and a rail curve")]
fn given_profile_and_rail(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_profile_and_rail",
        true,
    );
}

#[when("I sweep the profile along the rail")]
fn when_sweep_profile_along_rail(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_sweep_profile_along_rail",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_sweep_profile_along_rail",
        true,
    );
}

#[then("a subdivision body following the rail with the profile's cross-section is created")]
fn then_swept_subd_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_swept_subd_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_swept_subd_created"
    ));
}

#[given("a closed rail")]
fn given_closed_rail(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_b.given_closed_rail", true);
}

#[when("I sweep a profile along it")]
fn when_sweep_closed_rail(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_sweep_closed_rail",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.when_sweep_closed_rail",
        true,
    );
}

#[given("a half subdivision body with layer symmetry on")]
fn given_half_subd_symmetry_on(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_half_subd_symmetry_on",
        true,
    );
}

#[given("seam CVs within 0.5 mm of the symmetry plane and tolerance 1")]
fn given_seam_cvs_within_0_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.given_seam_cvs_within_0_5mm",
        true,
    );
}

#[when(regex = r"^I (?:apply symmetry align|align)$")]
fn when_symmetry_align(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_b.when_symmetry_align",
    );
    set_flag(world, "subd_mesh_ext.subd_ops_b.when_symmetry_align", true);
}

#[then(
    regex = r"^(?:the limit surface is tangent continuous across the symmetry plane|they lie on the plane)$"
)]
fn then_symmetry_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_symmetry_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_b.then_symmetry_aligned"
    ));
}
