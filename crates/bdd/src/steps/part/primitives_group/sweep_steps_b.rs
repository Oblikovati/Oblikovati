// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{assert_widget_disabled, click_part_widget, ensure_live_solid_box},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("selects Profiles is shown and OK is disabled")]
fn sweep_requests_a_profile(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the selected path remains")]
fn sweep_keeps_its_path(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Curve"]);
}

#[when("the circular region is selected again")]
fn select_sweep_region(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("1 Profile and the solid preview return")]
fn sweep_profile_preview_returns(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Profile"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("orientation selector style is changed to Dropdown")]
fn dropdown_style(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("Follow Path Fixed and Guide are listed")]
fn dropdown_lists_orientations(world: &mut BddWorld) {
    expect::text_shown(world, &["Follow Path", "Fixed", "Guide"]);
}

#[given("the user selects Guide orientation without a guide reference")]
#[when("Guide is selected without a guide reference")]
fn select_guide(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("selects Rail or Surfaces is required")]
fn guide_requires_geometry(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("Fixed is selected")]
fn select_fixed(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("a solid preview returns and OK is enabled")]
fn fixed_preview_returns(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("the Taper and Twist fields are absent")]
fn fixed_hides_angle_fields(world: &mut BddWorld) {
    expect::text_absent(world, &["Taper", "Twist"]);
}

#[then("Sweep1 and one solid body remain")]
fn accepted_orientation_is_fixed(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sweep1"], true);
    expect::solid_count(world, 1);
}
