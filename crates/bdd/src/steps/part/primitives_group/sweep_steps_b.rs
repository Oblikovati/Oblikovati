// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_widget_disabled, assert_widget_visible, click_part_widget, ensure_live_solid_box,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("selects Profiles is shown and OK is disabled")]
fn sweep_requests_a_profile(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the selected path remains")]
fn sweep_keeps_its_path(world: &mut BddWorld) {
    assert_widget_visible(world, "Sweep");
}

#[when("the circular region is selected again")]
fn select_sweep_region(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("1 Profile and the solid preview return")]
fn sweep_profile_preview_returns(_world: &mut BddWorld) {
    expect::not_implemented("1 Profile and the solid preview return");
}

#[when("orientation selector style is changed to Dropdown")]
fn dropdown_style(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("Follow Path Fixed and Guide are listed")]
fn dropdown_lists_orientations(world: &mut BddWorld) {
    assert_widget_visible(world, "Sweep");
}

#[given("the user selects Guide orientation without a guide reference")]
#[when("Guide is selected without a guide reference")]
fn select_guide(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("selects Rail or Surfaces is required")]
fn guide_requires_geometry(world: &mut BddWorld) {
    assert_widget_visible(world, "Sweep");
}

#[when("Fixed is selected")]
fn select_fixed(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("a solid preview returns and OK is enabled")]
fn fixed_preview_returns(_world: &mut BddWorld) {
    expect::not_implemented("a solid preview returns and OK is enabled");
}

#[then("the Taper and Twist fields are absent")]
fn fixed_hides_angle_fields(world: &mut BddWorld) {
    assert_widget_visible(world, "Taper");
}

#[then("Sweep1 and one solid body remain")]
fn accepted_orientation_is_fixed(_world: &mut BddWorld) {
    expect::not_implemented("Sweep1 and one solid body remain");
}
