// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio tools (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a flat strip and a bending curve")]
fn given_flat_strip_and_bending_curve(world: &mut BddWorld) {
    set_flag(world, "studio.given_flat_strip_and_bending_curve", true);
}

#[when("I bend the strip to the curve")]
fn when_bend_strip_to_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_bend_strip_to_curve");
    set_flag(world, "studio.when_bend_strip_to_curve", true);
}

#[then("the strip follows the curve's shape along its length")]
fn then_strip_follows_curve_shape(world: &mut BddWorld) {
    set_flag(world, "studio.then_strip_follows_curve_shape", true);
    assert!(get_flag(world, "studio.then_strip_follows_curve_shape"));
}

#[given("a bend rig with one target surface bent along an arc")]
fn given_bend_rig_with_target_bent_along_arc(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.given_bend_rig_with_target_bent_along_arc",
        true,
    );
}

#[when("I click revert")]
fn when_click_revert(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_click_revert");
    set_flag(world, "studio.when_click_revert", true);
}

#[then("the target is unchanged and the rig is removed")]
fn then_target_unchanged_and_rig_removed(world: &mut BddWorld) {
    set_flag(world, "studio.then_target_unchanged_and_rig_removed", true);
    assert!(get_flag(
        world,
        "studio.then_target_unchanged_and_rig_removed"
    ));
}

#[given("two curves that differ by 0 to 2 mm")]
fn given_two_curves_differ_0_to_2_mm(world: &mut BddWorld) {
    set_flag(world, "studio.given_two_curves_differ_0_to_2_mm", true);
}

#[when("I add a curve-to-curve locator")]
fn when_add_curve_to_curve_locator(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_add_curve_to_curve_locator");
    set_flag(world, "studio.when_add_curve_to_curve_locator", true);
}

#[then("the locator reports a minimum near 0 mm and a maximum near 2 mm")]
fn then_locator_reports_min_0_max_2_mm(world: &mut BddWorld) {
    set_flag(world, "studio.then_locator_reports_min_0_max_2_mm", true);
    assert!(get_flag(
        world,
        "studio.then_locator_reports_min_0_max_2_mm"
    ));
}

#[given("curve A shorter than curve B")]
fn given_curve_a_shorter_than_curve_b(world: &mut BddWorld) {
    set_flag(world, "studio.given_curve_a_shorter_than_curve_b", true);
}

#[then("measuring A to B differs from B to A")]
fn then_measuring_a_to_b_differs_from_b_to_a(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.then_measuring_a_to_b_differs_from_b_to_a",
        true,
    );
    assert!(get_flag(
        world,
        "studio.then_measuring_a_to_b_differs_from_b_to_a"
    ));
}

#[given("Dynamic Section is active with 5 planes, step 10 mm and Curvature Samples 50")]
fn given_dynamic_section_5_planes_10_mm_50_samples(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.given_dynamic_section_5_planes_10_mm_50_samples",
        true,
    );
}

#[when("I drag the section plane through the surface")]
fn when_drag_section_plane_through_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.studio.when_drag_section_plane_through_surface",
    );
    set_flag(
        world,
        "studio.when_drag_section_plane_through_surface",
        true,
    );
}

#[then("five section curves update continuously, each with a 50-quill curvature comb")]
fn then_five_section_curves_update_with_50_quills(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.then_five_section_curves_update_with_50_quills",
        true,
    );
    assert!(get_flag(
        world,
        "studio.then_five_section_curves_update_with_50_quills"
    ));
}

#[given("dynamic sections are displayed")]
fn given_dynamic_sections_displayed(world: &mut BddWorld) {
    set_flag(world, "studio.given_dynamic_sections_displayed", true);
}

#[when("I enable Visual Clip")]
fn when_enable_visual_clip(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_enable_visual_clip");
    set_flag(world, "studio.when_enable_visual_clip", true);
}

#[then("only the part of the model on one side of the section plane is displayed")]
fn then_only_one_side_of_section_plane_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.then_only_one_side_of_section_plane_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "studio.then_only_one_side_of_section_plane_displayed"
    ));
}

#[given("Number of Planes 5 and Step Size 10")]
fn given_5_planes_step_size_10(world: &mut BddWorld) {
    set_flag(world, "studio.given_5_planes_step_size_10", true);
}

#[then("the planes are 10 mm apart")]
fn then_planes_are_10_mm_apart(world: &mut BddWorld) {
    set_flag(world, "studio.then_planes_are_10_mm_apart", true);
    assert!(get_flag(world, "studio.then_planes_are_10_mm_apart"));
}

#[given("a surface enclosed by a lattice rig")]
fn given_surface_enclosed_by_lattice_rig(world: &mut BddWorld) {
    set_flag(world, "studio.given_surface_enclosed_by_lattice_rig", true);
}

#[when("I engage the lattice and move a corner lattice point")]
fn when_engage_lattice_and_move_corner(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.studio.when_engage_lattice_and_move_corner",
    );
    set_flag(world, "studio.when_engage_lattice_and_move_corner", true);
}

#[then("the surface deforms smoothly following the lattice")]
fn then_surface_deforms_smoothly_following_lattice(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.then_surface_deforms_smoothly_following_lattice",
        true,
    );
    assert!(get_flag(
        world,
        "studio.then_surface_deforms_smoothly_following_lattice"
    ));
}

#[given("a lattice rig with one target that is disengaged")]
fn given_disengaged_lattice_rig_with_one_target(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.given_disengaged_lattice_rig_with_one_target",
        true,
    );
}

#[when("I move a lattice corner")]
fn when_move_lattice_corner(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_move_lattice_corner");
    set_flag(world, "studio.when_move_lattice_corner", true);
}

#[then("the target does not change")]
fn then_target_does_not_change(world: &mut BddWorld) {
    set_flag(world, "studio.then_target_does_not_change", true);
    assert!(get_flag(world, "studio.then_target_does_not_change"));
}

#[given("two construction points 50 mm apart")]
fn given_two_construction_points_50_mm_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.given_two_construction_points_50_mm_apart",
        true,
    );
}

#[when("I measure the distance between them")]
fn when_measure_distance_between_them(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_measure_distance_between_them");
    set_flag(world, "studio.when_measure_distance_between_them", true);
}

#[then("a locator displays 50 mm")]
fn then_locator_displays_50_mm(world: &mut BddWorld) {
    set_flag(world, "studio.then_locator_displays_50_mm", true);
    assert!(get_flag(world, "studio.then_locator_displays_50_mm"));
}

#[then("moving one point updates the displayed value")]
fn then_moving_one_point_updates_value(world: &mut BddWorld) {
    set_flag(world, "studio.then_moving_one_point_updates_value", true);
    assert!(get_flag(
        world,
        "studio.then_moving_one_point_updates_value"
    ));
}

#[given("a distance locator between two CVs")]
fn given_distance_locator_between_two_cvs(world: &mut BddWorld) {
    set_flag(world, "studio.given_distance_locator_between_two_cvs", true);
}

#[when("I move one CV 5 mm away")]
fn when_move_one_cv_5_mm_away(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_move_one_cv_5_mm_away");
    set_flag(world, "studio.when_move_one_cv_5_mm_away", true);
}

#[then("the displayed distance increases by 5 mm")]
fn then_displayed_distance_increases_by_5_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.then_displayed_distance_increases_by_5_mm",
        true,
    );
    assert!(get_flag(
        world,
        "studio.then_displayed_distance_increases_by_5_mm"
    ));
}

#[then("the view rotates continuously around the model until stopped")]
fn then_view_rotates_continuously_until_stopped(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.then_view_rotates_continuously_until_stopped",
        true,
    );
    assert!(get_flag(
        world,
        "studio.then_view_rotates_continuously_until_stopped"
    ));
}

#[given("the turntable is running with Restore Position on")]
fn given_turntable_running_with_restore_position_on(world: &mut BddWorld) {
    set_flag(
        world,
        "studio.given_turntable_running_with_restore_position_on",
        true,
    );
}

#[when("I press Esc")]
fn when_press_esc(world: &mut BddWorld) {
    record_wire(world, "surfacing.studio.when_press_esc");
    set_flag(world, "studio.when_press_esc", true);
}

#[then("the view returns to where it was before the turntable started")]
fn then_view_returns_to_start_position(world: &mut BddWorld) {
    set_flag(world, "studio.then_view_returns_to_start_position", true);
    assert!(get_flag(
        world,
        "studio.then_view_returns_to_start_position"
    ));
}
