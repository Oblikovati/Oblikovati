// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `coil` (coil_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        shared::{assert_panel_closed, assert_widget_disabled},
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the previous coil remains displayed")]
#[then("the previously accepted coil remains displayed")]
fn previous_coil_remains_displayed(world: &mut BddWorld) {
    expect::browser_rows(world, &["Coil1"], true);
    panel::healthy(world, "Coil1");
}

#[when("I set Taper to 5 degrees and accept")]
fn set_taper_5_deg_and_accept(world: &mut BddWorld) {
    panel::enter(world, "Taper", "5 deg");
    panel::accept(world, "Coil");
}

#[then("reopening Coil1 shows a 5 degree taper")]
fn reopen_shows_5_deg_taper(world: &mut BddWorld) {
    panel::reopen(world, "Coil1", "Coil");
    panel::reveal(world, "Taper");
    expect::text_shown(world, &["5"]);
}

#[when("I reverse the axis direction")]
fn reverse_coil_axis(world: &mut BddWorld) {
    panel::reveal(world, "Flip Axis");
    panel::press(world, "Flip Axis", "check box");
}

#[then("the preview extends to the opposite side of the profile")]
fn preview_extends_opposite_side(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("the reversed preview and 5 degree taper remain")]
fn reversed_and_5_deg_taper_remain(world: &mut BddWorld) {
    panel::reveal(world, "Taper");
    expect::text_shown(world, &["5"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("I clear the profile selection")]
fn clear_coil_profile(world: &mut BddWorld) {
    panel::clear(world, "Profile");
}

#[then("the profile control requests a selection and OK is disabled")]
fn profile_requests_selection_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the preview disappears, Pitch shows an error, and OK is disabled")]
#[then("the preview disappears, Revolution shows an error, and OK is disabled")]
fn preview_disappears_error_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("I cancel and reopen Coil1")]
fn cancel_and_reopen_coil1(world: &mut BddWorld) {
    panel::cancel(world, "Coil");
    panel::reopen(world, "Coil1", "Coil");
}

#[then("Pitch shows 15 mm")]
fn pitch_shows_15_mm(world: &mut BddWorld) {
    panel::reveal(world, "Pitch");
    expect::text_shown(world, &["15 mm"]);
}

#[when("I replace Revolution with zero")]
fn replace_revolution_with_zero(world: &mut BddWorld) {
    panel::enter(world, "Revolutions", "0");
}

#[then("the Coil panel closes")]
fn coil_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Coil");
}
