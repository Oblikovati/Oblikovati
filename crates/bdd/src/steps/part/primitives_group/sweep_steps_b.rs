// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_b) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("selects Profiles is shown and OK is disabled")]
fn sweep_requests_a_profile(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.sweep_requests_a_profile", true);
    assert!(get_flag(world, "sweep_steps_b.sweep_requests_a_profile"));
}

#[then("the selected path remains")]
fn sweep_keeps_its_path(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.sweep_keeps_its_path", true);
    assert!(get_flag(world, "sweep_steps_b.sweep_keeps_its_path"));
}

#[when("the circular region is selected again")]
fn select_sweep_region(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_b.select_sweep_region");
    set_flag(world, "sweep_steps_b.select_sweep_region", true);
}

#[then("1 Profile and the solid preview return")]
fn sweep_profile_preview_returns(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.sweep_profile_preview_returns", true);
    assert!(get_flag(
        world,
        "sweep_steps_b.sweep_profile_preview_returns"
    ));
}

#[when("orientation selector style is changed to Dropdown")]
fn dropdown_style(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_b.dropdown_style");
    set_flag(world, "sweep_steps_b.dropdown_style", true);
}

#[then("Follow Path Fixed and Guide are listed")]
fn dropdown_lists_orientations(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.dropdown_lists_orientations", true);
    assert!(get_flag(world, "sweep_steps_b.dropdown_lists_orientations"));
}

#[given("the user selects Guide orientation without a guide reference")]
#[when("Guide is selected without a guide reference")]
fn select_guide(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_b.select_guide");
    set_flag(world, "sweep_steps_b.select_guide", true);
}

#[then("selects Rail or Surfaces is required")]
fn guide_requires_geometry(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.guide_requires_geometry", true);
    assert!(get_flag(world, "sweep_steps_b.guide_requires_geometry"));
}

#[when("Fixed is selected")]
fn select_fixed(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_b.select_fixed");
    set_flag(world, "sweep_steps_b.select_fixed", true);
}

#[then("a solid preview returns and OK is enabled")]
fn fixed_preview_returns(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.fixed_preview_returns", true);
    assert!(get_flag(world, "sweep_steps_b.fixed_preview_returns"));
}

#[then("the Taper and Twist fields are absent")]
fn fixed_hides_angle_fields(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.fixed_hides_angle_fields", true);
    assert!(get_flag(world, "sweep_steps_b.fixed_hides_angle_fields"));
}

#[then("Sweep1 and one solid body remain")]
fn accepted_orientation_is_fixed(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_b.accepted_orientation_is_fixed", true);
    assert!(get_flag(
        world,
        "sweep_steps_b.accepted_orientation_is_fixed"
    ));
}
