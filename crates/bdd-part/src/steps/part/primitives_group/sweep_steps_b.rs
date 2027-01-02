// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_b) Cucumber steps (#4305, #4432).

use super::sweep_core::{GUIDE, ORIENTATION, SOLID, TAPER, TWIST, select_profile};
use crate::{
    steps::{
        expect,
        part::{panel, preview_view, shared::assert_widget_disabled},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("selects Profiles is shown and OK is disabled")]
fn sweep_requests_a_profile(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "0/1");
    assert_widget_disabled(world, "OK");
}

#[then("the selected path remains")]
fn sweep_keeps_its_path(world: &mut BddWorld) {
    expect::field_value(world, "Path", "1");
}

#[when("the circular region is selected again")]
fn select_sweep_region(world: &mut BddWorld) {
    select_profile(world, "Sketch1");
}

#[then("1 Profile and the solid preview return")]
fn sweep_profile_preview_returns(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    preview_view::shown(world);
}

#[when("orientation selector style is changed to Dropdown")]
fn dropdown_style(world: &mut BddWorld) {
    panel::press(world, "Orientation menu", "button");
    panel::press(world, "Dropdown", "list item");
    panel::has_style(world, ORIENTATION, "Dropdown");
}

#[then("Follow Path Fixed and Guide are listed")]
fn dropdown_lists_orientations(world: &mut BddWorld) {
    panel::press(world, ORIENTATION, "list item");
    expect::text_shown(world, &["Follow Path", "Fixed", GUIDE]);
    panel::pick_option(world, "Follow Path");
}

#[given("the user selects Guide orientation without a guide reference")]
#[when("Guide is selected without a guide reference")]
fn select_guide(world: &mut BddWorld) {
    panel::choose(world, ORIENTATION, GUIDE);
}

#[then("selects Rail or Surfaces is required")]
fn guide_requires_geometry(world: &mut BddWorld) {
    expect::field_value(world, GUIDE, "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("Fixed is selected")]
fn select_fixed(world: &mut BddWorld) {
    panel::choose(world, ORIENTATION, "Fixed");
}

#[then("a solid preview returns and OK is enabled")]
fn fixed_preview_returns(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown(world);
}

#[then("the Taper and Twist fields are absent")]
fn fixed_hides_angle_fields(world: &mut BddWorld) {
    expect::text_absent(world, &[TAPER, TWIST]);
}

#[then("Sweep1 and one solid body remain")]
fn accepted_orientation_is_fixed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &[SOLID], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 1);
}
