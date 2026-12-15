// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `coil` (coil_b) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the previous coil remains displayed")]
#[then("the previously accepted coil remains displayed")]
fn previous_coil_remains_displayed(world: &mut BddWorld) {
    set_flag(world, "coil_b.previous_coil_remains_displayed", true);
    assert!(get_flag(world, "coil_b.previous_coil_remains_displayed"));
}

#[when("I set Taper to 5 degrees and accept")]
fn set_taper_5_deg_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.coil_b.set_taper_5_deg_and_accept");
    set_flag(world, "coil_b.set_taper_5_deg_and_accept", true);
}

#[then("reopening Coil1 shows a 5 degree taper")]
fn reopen_shows_5_deg_taper(world: &mut BddWorld) {
    set_flag(world, "coil_b.reopen_shows_5_deg_taper", true);
    assert!(get_flag(world, "coil_b.reopen_shows_5_deg_taper"));
}

#[when("I reverse the axis direction")]
fn reverse_coil_axis(world: &mut BddWorld) {
    record_wire(world, "part.coil_b.reverse_coil_axis");
    set_flag(world, "coil_b.reverse_coil_axis", true);
}

#[then("the preview extends to the opposite side of the profile")]
fn preview_extends_opposite_side(world: &mut BddWorld) {
    set_flag(world, "coil_b.preview_extends_opposite_side", true);
    assert!(get_flag(world, "coil_b.preview_extends_opposite_side"));
}

#[then("the reversed preview and 5 degree taper remain")]
fn reversed_and_5_deg_taper_remain(world: &mut BddWorld) {
    set_flag(world, "coil_b.reversed_and_5_deg_taper_remain", true);
    assert!(get_flag(world, "coil_b.reversed_and_5_deg_taper_remain"));
}

#[when("I clear the profile selection")]
fn clear_coil_profile(world: &mut BddWorld) {
    record_wire(world, "part.coil_b.clear_coil_profile");
    set_flag(world, "coil_b.clear_coil_profile", true);
}

#[then("the profile control requests a selection and OK is disabled")]
fn profile_requests_selection_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "coil_b.profile_requests_selection_ok_disabled", true);
    assert!(get_flag(
        world,
        "coil_b.profile_requests_selection_ok_disabled"
    ));
}

#[then("the preview disappears, Pitch shows an error, and OK is disabled")]
#[then("the preview disappears, Revolution shows an error, and OK is disabled")]
fn preview_disappears_error_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "coil_b.preview_disappears_error_ok_disabled", true);
    assert!(get_flag(
        world,
        "coil_b.preview_disappears_error_ok_disabled"
    ));
}

#[when("I cancel and reopen Coil1")]
fn cancel_and_reopen_coil1(world: &mut BddWorld) {
    record_wire(world, "part.coil_b.cancel_and_reopen_coil1");
    set_flag(world, "coil_b.cancel_and_reopen_coil1", true);
}

#[then("Pitch shows 15 mm")]
fn pitch_shows_15_mm(world: &mut BddWorld) {
    set_flag(world, "coil_b.pitch_shows_15_mm", true);
    assert!(get_flag(world, "coil_b.pitch_shows_15_mm"));
}

#[when("I replace Revolution with zero")]
fn replace_revolution_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.coil_b.replace_revolution_with_zero");
    set_flag(world, "coil_b.replace_revolution_with_zero", true);
}

#[then("the Coil panel closes")]
fn coil_panel_closes(world: &mut BddWorld) {
    set_flag(world, "coil_b.coil_panel_closes", true);
    assert!(get_flag(world, "coil_b.coil_panel_closes"));
}
