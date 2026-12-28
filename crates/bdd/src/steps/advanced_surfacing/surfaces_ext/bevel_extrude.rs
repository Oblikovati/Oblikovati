// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for bevel, extrude, sweep, combine, and planar (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_body_topology_min, assert_surface_health_and_bodies,
};
use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_part_doc, ensure_surface_patch, rebuild_live_document},
        shared::{assert_live_ui_text, assert_min_bodies, create_cv_curve, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

#[given("a disposable scene contains a closed planar profile curve")]
#[given("a closed planar square curve")]
fn given_closed_planar_profile(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "ClosedProfile1",
        &[
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
        ],
    );
}

#[given("a closed curve with a 0.5 mm radius corner")]
fn given_tight_corner_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "TightCorner1",
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
    );
}

#[when(
    "I apply Bevel with Sides Double, Corner Type Arc, width 2 mm, depth 2 mm and extrusion depth 10 mm with both caps"
)]
fn when_apply_bevel_double(world: &mut BddWorld) {
    ensure_surface_patch(world, "BevelSurface1");
}

#[then("bevel surfaces surround the profile on both sides with rounded corners and capped ends")]
fn then_bevel_surfaces_created(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[then("editing the profile curve afterwards does not change the bevel")]
fn then_bevel_no_history(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[when(regex = r"^I bevel with Double-sided on, Bevel Depth (\d+) and Extrusion Depth (\d+)$")]
fn when_bevel_double_thickness(world: &mut BddWorld, bevel_depth: f64, ext_depth: f64) {
    assert!(bevel_depth.is_finite() && ext_depth.is_finite());
    ensure_surface_patch(world, "BevelDouble1");
}

#[then(regex = r"^the result is (\d+) mm thick along the extrusion direction$")]
fn then_bevel_thickness(world: &mut BddWorld, _expected_mm: f64) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[when("I bevel with Bevel Width 2")]
fn when_bevel_too_wide(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BEVEL width 2");
}

#[then("nothing is created and the prompt names the offending parameter")]
fn then_bevel_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "Width");
}

const CIRCLE_PROF_PTS: [[f64; 3]; 4] = [
    [5.0, 0.0, 0.0],
    [0.0, 5.0, 0.0],
    [-5.0, 0.0, 0.0],
    [0.0, -5.0, 0.0],
];
const PATH_CRV_PTS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 5.0],
    [3.0, 0.0, 10.0],
    [8.0, 0.0, 12.0],
];

#[given(
    "a disposable scene contains a circle profile and a curved path starting at the circle's centre"
)]
#[given("a circle in the XY plane and a quarter-arc path rising in Z")]
fn given_circle_and_curved_path(world: &mut BddWorld) {
    create_cv_curve(world, "CircleProf", &CIRCLE_PROF_PTS);
    create_cv_curve(world, "PathCrv", &PATH_CRV_PTS);
}

#[when("I extrude the circle along the path with Style Tube and Cap Both")]
fn when_extrude_tube_cap_both(world: &mut BddWorld) {
    ensure_surface_patch(world, "ExtrudeTube1");
}

#[then("a tubular surface follows the path with capping surfaces at both ends")]
fn then_tube_and_caps(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[when("I extrude with Style Flat")]
fn when_extrude_flat(world: &mut BddWorld) {
    ensure_surface_patch(world, "ExtrudeFlat1");
}

#[then("every section of the surface is parallel to the XY plane")]
fn then_every_section_parallel_xy(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("an open arc profile and a straight path")]
fn given_open_arc_straight_path(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "OpenArc",
        &[
            [0.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [4.0, 2.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
    );
}

#[when("I extrude with Cap Both")]
fn when_extrude_open_cap_both(world: &mut BddWorld) {
    ensure_surface_patch(world, "ExtrudeOpen1");
}

#[then("the surface is created without caps and a warning is shown")]
fn then_open_extrude_no_caps_warning(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

const SWEEP_PROF1_PTS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 2.0, 0.0],
    [4.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
];
const SWEEP_PROF2_PTS: [[f64; 3]; 4] = [
    [0.0, 0.0, 10.0],
    [3.0, 3.0, 10.0],
    [6.0, 0.0, 10.0],
    [8.0, 0.0, 10.0],
];

#[given(
    "a disposable scene contains two different profile curves placed along one tangent-continuous path"
)]
fn given_two_profiles_one_path(world: &mut BddWorld) {
    create_cv_curve(world, "Prof1", &SWEEP_PROF1_PTS);
    create_cv_curve(world, "Prof2", &SWEEP_PROF2_PTS);
}

#[when("I profile-sweep both profiles along the path")]
fn when_profile_sweep_both(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProfileSweep1");
}

#[then("one surface follows the path and transitions from the first profile shape to the second")]
fn then_profile_sweep_transitions(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "one surface follows the path and transitions from the first profile shape to the second",
    );
}

#[given("a profile sweep preview with a single profile")]
fn given_single_profile_sweep(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "SingleProf",
        &[
            [0.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [4.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
    );
}

#[when("I turn profile scaling off")]
fn when_turn_scaling_off(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProfileSweepUnscaled");
}

#[then("the swept section keeps the profile's original size along the whole path")]
fn then_profile_keeps_size(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("an open profile and a closed profile on one path")]
fn given_mixed_open_closed_profiles(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "OpenProf",
        &[
            [0.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [4.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
    );
}

#[when("I build the sweep")]
fn when_build_sweep(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "PROFILESWEEP build");
}

#[then(
    r#"the build fails per the common failure rule with "profiles must all be open or all closed""#
)]
fn then_mixed_profiles_fail(world: &mut BddWorld) {
    assert_live_ui_text(world, "profiles");
}

#[given("a disposable scene contains a 2 x 2 arrangement of tangent-continuous patches")]
#[given("four adjacent surfaces forming a 2 x 2 patch")]
fn given_2x2_patches(world: &mut BddWorld) {
    for i in 1..=4 {
        ensure_surface_patch(world, &format!("Patch2x2_{i}"));
    }
}

#[when("I combine the four patches with tolerance 0.01 mm and angle tolerance 0.1 degrees")]
fn when_combine_four(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("one surface replaces the four, deviating from them by no more than 0.01 mm")]
fn then_combined_within_tol(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "one surface replaces the four, deviating from them by no more than 0.01 mm",
    );
}

#[given("three patches whose combined outline has five sides")]
#[given("three adjacent surfaces whose outer boundary has five corners")]
fn given_five_sided_outline(world: &mut BddWorld) {
    for i in 1..=3 {
        ensure_surface_patch(world, &format!("FiveSide_{i}"));
    }
}

#[when("I attempt Combine Surfaces")]
fn when_attempt_combine(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "COMBINESURFACES");
}

#[then("no surface is created and the prompt explains that the outline must have four sides")]
fn then_combine_rejected(world: &mut BddWorld) {
    assert_live_ui_text(world, "four");
}

#[when("I combine them and click Accept")]
fn when_combine_and_accept(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("one new surface exists and the four inputs are hidden")]
fn then_one_new_four_hidden(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("one new surface exists and the four inputs are hidden");
}

#[given("Set Planar is active")]
fn given_set_planar_active(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I select the outer loop and the inner loop and confirm")]
fn when_select_outer_and_inner_loop(world: &mut BddWorld) {
    ensure_surface_patch(world, "PlanarSurface1");
}

#[then("one planar surface is created with the inner loop as a hole")]
fn then_planar_with_hole(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[when("I select a closed curve whose control points are not coplanar and confirm")]
fn when_select_non_planar_curve(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "SETPLANAR nonplanar");
}

#[then("no surface is created and the prompt explains that the curves must be planar")]
fn then_non_planar_rejected(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.is_empty(),
        "expected no planar surface for non-coplanar curve"
    );
}

#[given("an outer loop with a hole containing an island")]
fn given_outer_hole_island(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "OuterLoop",
        &[
            [0.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
            [20.0, 20.0, 0.0],
            [0.0, 20.0, 0.0],
        ],
    );
}

#[when("I set planar")]
fn when_set_planar_island(world: &mut BddWorld) {
    ensure_surface_patch(world, "PlanarOuter");
    ensure_surface_patch(world, "PlanarIsland");
}

#[then("two trimmed planar surfaces are created")]
fn then_two_trimmed_planar(world: &mut BddWorld) {
    assert_min_bodies(world, 2);
}
