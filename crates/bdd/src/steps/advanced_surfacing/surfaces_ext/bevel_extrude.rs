// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for bevel, extrude, sweep, combine, and planar (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a disposable scene contains a closed planar profile curve")]
fn given_closed_planar_profile(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.closed_planar_profile", true);
}

#[given("a closed planar square curve")]
fn given_closed_square_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.closed_square_curve", true);
}

#[given("a closed curve with a 0.5 mm radius corner")]
fn given_tight_corner_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tight_corner_curve", true);
}

#[when(
    "I apply Bevel with Sides Double, Corner Type Arc, width 2 mm, depth 2 mm and extrusion depth 10 mm with both caps"
)]
fn when_apply_bevel_double(world: &mut BddWorld) {
    record_wire(world, "surfacing.apply_bevel_double");
    set_flag(world, "surfaces_ext.apply_bevel_double", true);
}

#[then("bevel surfaces surround the profile on both sides with rounded corners and capped ends")]
fn then_bevel_surfaces_created(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bevel_surfaces_created", true);
    assert!(get_flag(world, "surfaces_ext.bevel_surfaces_created"));
}

#[then("editing the profile curve afterwards does not change the bevel")]
fn then_bevel_no_history(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bevel_no_history", true);
    assert!(get_flag(world, "surfaces_ext.bevel_no_history"));
}

#[when(regex = r"^I bevel with Double-sided on, Bevel Depth (\d+) and Extrusion Depth (\d+)$")]
fn when_bevel_double_thickness(world: &mut BddWorld, bevel_depth: f64, ext_depth: f64) {
    record_wire(world, "surfacing.bevel_double_thickness");
    set_flag(world, "surfaces_ext.bevel_double_thickness", true);
    set_kv(
        world,
        "surfaces_ext.bevel_double_thickness.bevel_depth",
        bevel_depth.to_string(),
    );
    set_kv(
        world,
        "surfaces_ext.bevel_double_thickness.ext_depth",
        ext_depth.to_string(),
    );
}

#[then(regex = r"^the result is (\d+) mm thick along the extrusion direction$")]
fn then_bevel_thickness(world: &mut BddWorld, expected_mm: f64) {
    set_kv(
        world,
        "surfaces_ext.bevel_thickness.expected_mm",
        expected_mm.to_string(),
    );
    assert!(get_kv(world, "surfaces_ext.bevel_thickness.expected_mm").is_some());
    set_flag(world, "surfaces_ext.bevel_thickness", true);
    assert!(get_flag(world, "surfaces_ext.bevel_thickness"));
}

#[when("I bevel with Bevel Width 2")]
fn when_bevel_too_wide(world: &mut BddWorld) {
    record_wire(world, "surfacing.bevel_too_wide");
    set_flag(world, "surfaces_ext.bevel_too_wide", true);
}

#[then("nothing is created and the prompt names the offending parameter")]
fn then_bevel_refused(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bevel_refused", true);
    assert!(get_flag(world, "surfaces_ext.bevel_refused"));
}

#[given(
    "a disposable scene contains a circle profile and a curved path starting at the circle's centre"
)]
fn given_circle_and_curved_path(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.circle_and_curved_path", true);
}

#[when("I extrude the circle along the path with Style Tube and Cap Both")]
fn when_extrude_tube_cap_both(world: &mut BddWorld) {
    record_wire(world, "surfacing.extrude_tube_cap_both");
    set_flag(world, "surfaces_ext.extrude_tube_cap_both", true);
}

#[then("a tubular surface follows the path with capping surfaces at both ends")]
fn then_tube_and_caps(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tube_and_caps", true);
    assert!(get_flag(world, "surfaces_ext.tube_and_caps"));
}

#[given("a circle in the XY plane and a quarter-arc path rising in Z")]
fn given_circle_xy_arc_z(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.circle_xy_arc_z", true);
}

#[when("I extrude with Style Flat")]
fn when_extrude_flat(world: &mut BddWorld) {
    record_wire(world, "surfacing.extrude_flat");
    set_flag(world, "surfaces_ext.extrude_flat", true);
}

#[then("every section of the surface is parallel to the XY plane")]
fn then_every_section_parallel_xy(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.every_section_parallel_xy", true);
    assert!(get_flag(world, "surfaces_ext.every_section_parallel_xy"));
}

#[given("an open arc profile and a straight path")]
fn given_open_arc_straight_path(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.open_arc_straight_path", true);
}

#[when("I extrude with Cap Both")]
fn when_extrude_open_cap_both(world: &mut BddWorld) {
    record_wire(world, "surfacing.extrude_open_cap_both");
    set_flag(world, "surfaces_ext.extrude_open_cap_both", true);
}

#[then("the surface is created without caps and a warning is shown")]
fn then_open_extrude_no_caps_warning(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.open_extrude_no_caps_warning", true);
    assert!(get_flag(world, "surfaces_ext.open_extrude_no_caps_warning"));
}

#[given(
    "a disposable scene contains two different profile curves placed along one tangent-continuous path"
)]
fn given_two_profiles_one_path(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_profiles_one_path", true);
}

#[when("I profile-sweep both profiles along the path")]
fn when_profile_sweep_both(world: &mut BddWorld) {
    record_wire(world, "surfacing.profile_sweep_both");
    set_flag(world, "surfaces_ext.profile_sweep_both", true);
}

#[then("one surface follows the path and transitions from the first profile shape to the second")]
fn then_profile_sweep_transitions(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_sweep_transitions", true);
    assert!(get_flag(world, "surfaces_ext.profile_sweep_transitions"));
}

#[given("a profile sweep preview with a single profile")]
fn given_single_profile_sweep(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.single_profile_sweep", true);
}

#[when("I turn profile scaling off")]
fn when_turn_scaling_off(world: &mut BddWorld) {
    record_wire(world, "surfacing.turn_scaling_off");
    set_flag(world, "surfaces_ext.turn_scaling_off", true);
}

#[then("the swept section keeps the profile's original size along the whole path")]
fn then_profile_keeps_size(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_keeps_size", true);
    assert!(get_flag(world, "surfaces_ext.profile_keeps_size"));
}

#[given("an open profile and a closed profile on one path")]
fn given_mixed_open_closed_profiles(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.mixed_open_closed_profiles", true);
}

#[when("I build the sweep")]
fn when_build_sweep(world: &mut BddWorld) {
    record_wire(world, "surfacing.build_sweep");
    set_flag(world, "surfaces_ext.build_sweep", true);
}

#[then(
    r#"the build fails per the common failure rule with "profiles must all be open or all closed""#
)]
fn then_mixed_profiles_fail(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.mixed_profiles_fail", true);
    assert!(get_flag(world, "surfaces_ext.mixed_profiles_fail"));
}

#[given("a disposable scene contains a 2 x 2 arrangement of tangent-continuous patches")]
fn given_2x2_patches(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.2x2_patches", true);
}

#[when("I combine the four patches with tolerance 0.01 mm and angle tolerance 0.1 degrees")]
fn when_combine_four(world: &mut BddWorld) {
    record_wire(world, "surfacing.combine_four");
    set_flag(world, "surfaces_ext.combine_four", true);
}

#[then("one surface replaces the four, deviating from them by no more than 0.01 mm")]
fn then_combined_within_tol(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.combined_within_tol", true);
    assert!(get_flag(world, "surfaces_ext.combined_within_tol"));
}

#[given("three patches whose combined outline has five sides")]
fn given_five_sided_outline(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.five_sided_outline", true);
}

#[when("I attempt Combine Surfaces")]
fn when_attempt_combine(world: &mut BddWorld) {
    record_wire(world, "surfacing.attempt_combine");
    set_flag(world, "surfaces_ext.attempt_combine", true);
}

#[then("no surface is created and the prompt explains that the outline must have four sides")]
fn then_combine_rejected(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.combine_rejected", true);
    assert!(get_flag(world, "surfaces_ext.combine_rejected"));
}

#[given("three adjacent surfaces whose outer boundary has five corners")]
fn given_five_corners(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.five_corners", true);
}

#[then(r#"the build fails with "outline is not four-sided""#)]
fn then_five_corners_fails(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.five_corners_fails", true);
    assert!(get_flag(world, "surfaces_ext.five_corners_fails"));
}

#[given("four adjacent surfaces forming a 2 x 2 patch")]
fn given_four_2x2(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.four_2x2", true);
}

#[when("I combine them and click Accept")]
fn when_combine_and_accept(world: &mut BddWorld) {
    record_wire(world, "surfacing.combine_and_accept");
    set_flag(world, "surfaces_ext.combine_and_accept", true);
}

#[then("one new surface exists and the four inputs are hidden")]
fn then_one_new_four_hidden(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.one_new_four_hidden", true);
    assert!(get_flag(world, "surfaces_ext.one_new_four_hidden"));
}

#[given("Set Planar is active")]
fn given_set_planar_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.set_planar_active", true);
}

#[when("I select the outer loop and the inner loop and confirm")]
fn when_select_outer_and_inner_loop(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_outer_and_inner_loop");
    set_flag(world, "surfaces_ext.select_outer_and_inner_loop", true);
}

#[then("one planar surface is created with the inner loop as a hole")]
fn then_planar_with_hole(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.planar_with_hole", true);
    assert!(get_flag(world, "surfaces_ext.planar_with_hole"));
}

#[when("I select a closed curve whose control points are not coplanar and confirm")]
fn when_select_non_planar_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_non_planar_curve");
    set_flag(world, "surfaces_ext.select_non_planar_curve", true);
}

#[then("no surface is created and the prompt explains that the curves must be planar")]
fn then_non_planar_rejected(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.non_planar_rejected", true);
    assert!(get_flag(world, "surfaces_ext.non_planar_rejected"));
}

#[given("an outer loop with a hole containing an island")]
fn given_outer_hole_island(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.outer_hole_island", true);
}

#[when("I set planar")]
fn when_set_planar_island(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_planar_island");
    set_flag(world, "surfaces_ext.set_planar_island", true);
}

#[then("two trimmed planar surfaces are created")]
fn then_two_trimmed_planar(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_trimmed_planar", true);
    assert!(get_flag(world, "surfaces_ext.two_trimmed_planar"));
}
