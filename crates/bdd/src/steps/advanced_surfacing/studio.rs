// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio tools (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, undo_live_transaction,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a flat strip and a bending curve")]
fn given_flat_strip_and_bending_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I bend the strip to the curve")]
fn when_bend_strip_to_curve(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the strip follows the curve's shape along its length")]
fn then_strip_follows_curve_shape(_world: &mut BddWorld) {
    expect::not_implemented("the strip follows the curve's shape along its length");
}

#[given("a bend rig with one target surface bent along an arc")]
fn given_bend_rig_with_target_bent_along_arc(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I click revert")]
fn when_click_revert(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the target is unchanged and the rig is removed")]
fn then_target_unchanged_and_rig_removed(_world: &mut BddWorld) {
    expect::not_implemented("the target is unchanged and the rig is removed");
}

#[given("two curves that differ by 0 to 2 mm")]
fn given_two_curves_differ_0_to_2_mm(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I add a curve-to-curve locator")]
fn when_add_curve_to_curve_locator(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the locator reports a minimum near 0 mm and a maximum near 2 mm")]
fn then_locator_reports_min_0_max_2_mm(_world: &mut BddWorld) {
    expect::not_implemented("the locator reports a minimum near 0 mm and a maximum near 2 mm");
}

#[given("curve A shorter than curve B")]
fn given_curve_a_shorter_than_curve_b(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[then("measuring A to B differs from B to A")]
fn then_measuring_a_to_b_differs_from_b_to_a(_world: &mut BddWorld) {
    expect::not_implemented("measuring A to B differs from B to A");
}

#[given("Dynamic Section is active with 5 planes, step 10 mm and Curvature Samples 50")]
fn given_dynamic_section_5_planes_10_mm_50_samples(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I drag the section plane through the surface")]
fn when_drag_section_plane_through_surface(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("five section curves update continuously, each with a 50-quill curvature comb")]
fn then_five_section_curves_update_with_50_quills(_world: &mut BddWorld) {
    expect::not_implemented(
        "five section curves update continuously, each with a 50-quill curvature comb",
    );
}

#[given("dynamic sections are displayed")]
fn given_dynamic_sections_displayed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I enable Visual Clip")]
fn when_enable_visual_clip(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("only the part of the model on one side of the section plane is displayed")]
fn then_only_one_side_of_section_plane_displayed(_world: &mut BddWorld) {
    expect::not_implemented(
        "only the part of the model on one side of the section plane is displayed",
    );
}

#[given("Number of Planes 5 and Step Size 10")]
fn given_5_planes_step_size_10(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the planes are 10 mm apart")]
fn then_planes_are_10_mm_apart(_world: &mut BddWorld) {
    expect::not_implemented("the planes are 10 mm apart");
}

#[given("a surface enclosed by a lattice rig")]
fn given_surface_enclosed_by_lattice_rig(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I engage the lattice and move a corner lattice point")]
fn when_engage_lattice_and_move_corner(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the surface deforms smoothly following the lattice")]
fn then_surface_deforms_smoothly_following_lattice(_world: &mut BddWorld) {
    expect::not_implemented("the surface deforms smoothly following the lattice");
}

#[given("a lattice rig with one target that is disengaged")]
fn given_disengaged_lattice_rig_with_one_target(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I move a lattice corner")]
fn when_move_lattice_corner(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the target does not change")]
fn then_target_does_not_change(_world: &mut BddWorld) {
    expect::not_implemented("the target does not change");
}

#[given("two construction points 50 mm apart")]
fn given_two_construction_points_50_mm_apart(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I measure the distance between them")]
fn when_measure_distance_between_them(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a locator displays 50 mm")]
fn then_locator_displays_50_mm(_world: &mut BddWorld) {
    expect::not_implemented("a locator displays 50 mm");
}

#[then("moving one point updates the displayed value")]
fn then_moving_one_point_updates_value(_world: &mut BddWorld) {
    expect::not_implemented("moving one point updates the displayed value");
}

#[given("a distance locator between two CVs")]
fn given_distance_locator_between_two_cvs(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I move one CV 5 mm away")]
fn when_move_one_cv_5_mm_away(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the displayed distance increases by 5 mm")]
fn then_displayed_distance_increases_by_5_mm(_world: &mut BddWorld) {
    expect::not_implemented("the displayed distance increases by 5 mm");
}

#[then("the view rotates continuously around the model until stopped")]
fn then_view_rotates_continuously_until_stopped(_world: &mut BddWorld) {
    expect::not_implemented("the view rotates continuously around the model until stopped");
}

#[given("the turntable is running with Restore Position on")]
fn given_turntable_running_with_restore_position_on(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I press Esc")]
fn when_press_esc(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the view returns to where it was before the turntable started")]
fn then_view_returns_to_start_position(_world: &mut BddWorld) {
    expect::not_implemented("the view returns to where it was before the turntable started");
}
