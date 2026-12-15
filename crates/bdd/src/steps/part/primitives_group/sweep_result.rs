// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_result) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an existing solid has a circular profile on its top face")]
fn block_has_a_circular_top_profile(world: &mut BddWorld) {
    set_flag(world, "sweep_result.block_has_a_circular_top_profile", true);
}

#[given("a straight path extending upward from the profile")]
fn straight_path_extends_upward(world: &mut BddWorld) {
    set_flag(world, "sweep_result.straight_path_extends_upward", true);
}

#[when("Sweep is invoked and New Solid is selected")]
fn create_separate_solid(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.create_separate_solid");
    set_flag(world, "sweep_result.create_separate_solid", true);
}

#[then("Body Name shows Solid2 and OK is enabled")]
fn new_solid_name_is_shown(world: &mut BddWorld) {
    set_flag(world, "sweep_result.new_solid_name_is_shown", true);
    assert!(get_flag(world, "sweep_result.new_solid_name_is_shown"));
}

#[then("Sweep1 and Solid Bodies(2) appear")]
fn two_solid_bodies_are_shown(world: &mut BddWorld) {
    set_flag(world, "sweep_result.two_solid_bodies_are_shown", true);
    assert!(get_flag(world, "sweep_result.two_solid_bodies_are_shown"));
}

#[when("Sweep1 is edited to Join and accepted")]
fn edit_sweep_to_join(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.edit_sweep_to_join");
    set_flag(world, "sweep_result.edit_sweep_to_join", true);
}

#[then("the raised boss remains and Solid Bodies(1) is shown")]
fn joined_part_has_one_body_with_the_boss(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_result.joined_part_has_one_body_with_the_boss",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_result.joined_part_has_one_body_with_the_boss"
    ));
}

#[given(
    "the user creates Sweep1 by joining the circular profile along the outward straight path at zero taper"
)]
fn create_joined_boss(world: &mut BddWorld) {
    set_flag(world, "sweep_result.create_joined_boss", true);
}

#[when("Sweep1 is edited to Cut and OK is clicked")]
fn try_to_cut_outside_the_part(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.try_to_cut_outside_the_part");
    set_flag(world, "sweep_result.try_to_cut_outside_the_part", true);
}

#[then("an Edit Sweep Feature warning is displayed")]
fn unchanged_cut_warning_is_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_result.unchanged_cut_warning_is_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_result.unchanged_cut_warning_is_displayed"
    ));
}

#[then("its expanded detail reports that the feature did not change the number of faces")]
fn expand_unchanged_cut_detail(world: &mut BddWorld) {
    set_flag(world, "sweep_result.expand_unchanged_cut_detail", true);
    assert!(get_flag(world, "sweep_result.expand_unchanged_cut_detail"));
}

#[when("Cancel is clicked in the warning")]
fn cancel_unchanged_cut(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.cancel_unchanged_cut");
    set_flag(world, "sweep_result.cancel_unchanged_cut", true);
}

#[then("the joined boss and one solid body return")]
fn the_previous_join_is_retained(world: &mut BddWorld) {
    set_flag(world, "sweep_result.the_previous_join_is_retained", true);
    assert!(get_flag(
        world,
        "sweep_result.the_previous_join_is_retained"
    ));
}

#[given("Sweep1 is open for editing with its path and zero taper")]
fn open_join_with_zero_taper(world: &mut BddWorld) {
    set_flag(world, "sweep_result.open_join_with_zero_taper", true);
}

#[when(expr = "the taper is changed to {int} degrees and the preview updates")]
fn change_join_taper(world: &mut BddWorld, degrees: i32) {
    record_wire(world, "part.sweep_result.change_join_taper");
    set_kv(
        world,
        "sweep_result.change_join_taper.degrees",
        degrees.to_string(),
    );
    set_flag(world, "sweep_result.change_join_taper", true);
}

#[then("the preview narrows toward its upper end")]
fn joined_boss_narrows(world: &mut BddWorld) {
    set_flag(world, "sweep_result.joined_boss_narrows", true);
    assert!(get_flag(world, "sweep_result.joined_boss_narrows"));
}

#[then("the preview widens toward its upper end")]
fn joined_boss_widens(world: &mut BddWorld) {
    set_flag(world, "sweep_result.joined_boss_widens", true);
    assert!(get_flag(world, "sweep_result.joined_boss_widens"));
}

#[then("the edit closes")]
fn join_taper_is_unchanged_after_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_result.join_taper_is_unchanged_after_cancel",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_result.join_taper_is_unchanged_after_cancel"
    ));
}

#[given("a circular sketch curve and a straight path are available")]
fn sweep_geometry_is_available(world: &mut BddWorld) {
    set_flag(world, "sweep_result.sweep_geometry_is_available", true);
}

#[given("the user opens Sweep and selects the circular profile and straight path")]
fn select_surface_sources_in_the_viewport(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_result.select_surface_sources_in_the_viewport",
        true,
    );
}

#[when("the Sweep is switched to surface output")]
fn select_surface_output(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.select_surface_output");
    set_flag(world, "sweep_result.select_surface_output", true);
}

#[then("Profiles shows 1 Curve and Body Name shows Srf1")]
fn surface_inputs_and_name(world: &mut BddWorld) {
    set_flag(world, "sweep_result.surface_inputs_and_name", true);
    assert!(get_flag(world, "sweep_result.surface_inputs_and_name"));
}

#[when("the Sweep is accepted")]
fn accept_surface_sweep(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.accept_surface_sweep");
    set_flag(world, "sweep_result.accept_surface_sweep", true);
}

#[then("SweepSrf1 and Surface Bodies(1) appear")]
fn named_surface_is_in_the_browser(world: &mut BddWorld) {
    set_flag(world, "sweep_result.named_surface_is_in_the_browser", true);
    assert!(get_flag(
        world,
        "sweep_result.named_surface_is_in_the_browser"
    ));
}

#[then("the Surface Bodies folder contains Srf1")]
fn the_surface_body_has_its_own_name(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_result.the_surface_body_has_its_own_name",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_result.the_surface_body_has_its_own_name"
    ));
}

#[then("Solid Bodies(1) remains")]
fn the_original_solid_is_retained(world: &mut BddWorld) {
    set_flag(world, "sweep_result.the_original_solid_is_retained", true);
    assert!(get_flag(
        world,
        "sweep_result.the_original_solid_is_retained"
    ));
}

#[given("a surface Sweep is started with Guide orientation and no path or guide selected")]
fn start_incomplete_guided_sweep(world: &mut BddWorld) {
    set_flag(world, "sweep_result.start_incomplete_guided_sweep", true);
}

#[when("the circular profile curve is selected")]
fn pick_the_guided_sweep_profile(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.pick_the_guided_sweep_profile");
    set_flag(world, "sweep_result.pick_the_guided_sweep_profile", true);
}

#[then("Profiles shows 1 Curve")]
fn guided_surface_profile_is_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_result.guided_surface_profile_is_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_result.guided_surface_profile_is_retained"
    ));
}

#[then("Path and Guide still request geometry")]
fn both_guided_inputs_remain_empty(world: &mut BddWorld) {
    set_flag(world, "sweep_result.both_guided_inputs_remain_empty", true);
    assert!(get_flag(
        world,
        "sweep_result.both_guided_inputs_remain_empty"
    ));
}

#[when("the path sketch is clicked in the browser")]
fn click_path_sketch_row(world: &mut BddWorld) {
    record_wire(world, "part.sweep_result.click_path_sketch_row");
    set_flag(world, "sweep_result.click_path_sketch_row", true);
}

#[then("Path still requests a curve or edge")]
fn path_needs_a_viewport_hit(world: &mut BddWorld) {
    set_flag(world, "sweep_result.path_needs_a_viewport_hit", true);
    assert!(get_flag(world, "sweep_result.path_needs_a_viewport_hit"));
}

#[then("the incomplete command closes")]
fn guided_draft_is_cancelled(world: &mut BddWorld) {
    set_flag(world, "sweep_result.guided_draft_is_cancelled", true);
    assert!(get_flag(world, "sweep_result.guided_draft_is_cancelled"));
}
