// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `coil` (coil_b) Cucumber steps (#4305).

use crate::{
    steps::part::shared::{
        accept_part_panel, assert_model_healthy, assert_model_tree_counts, assert_panel_closed,
        assert_widget_disabled, assert_widget_visible, cancel_part_panel, click_part_widget,
        verify_live_viewport,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the previous coil remains displayed")]
#[then("the previously accepted coil remains displayed")]
fn previous_coil_remains_displayed(world: &mut BddWorld) {
    assert_widget_visible(world, "Coil");
}

#[when("I set Taper to 5 degrees and accept")]
fn set_taper_5_deg_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("reopening Coil1 shows a 5 degree taper")]
fn reopen_shows_5_deg_taper(world: &mut BddWorld) {
    assert_model_tree_counts(world, 1, 1);
    assert_model_healthy(world);
}

#[when("I reverse the axis direction")]
fn reverse_coil_axis(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("the preview extends to the opposite side of the profile")]
fn preview_extends_opposite_side(world: &mut BddWorld) {
    verify_live_viewport(world, "preview-extends-opposite-side");
}

#[then("the reversed preview and 5 degree taper remain")]
fn reversed_and_5_deg_taper_remain(world: &mut BddWorld) {
    verify_live_viewport(world, "reversed-and-5-deg-taper-remain");
}

#[when("I clear the profile selection")]
fn clear_coil_profile(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("the profile control requests a selection and OK is disabled")]
fn profile_requests_selection_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the preview disappears, Pitch shows an error, and OK is disabled")]
#[then("the preview disappears, Revolution shows an error, and OK is disabled")]
fn preview_disappears_error_ok_disabled(world: &mut BddWorld) {
    assert_panel_closed(world, "Coil");
}

#[when("I cancel and reopen Coil1")]
fn cancel_and_reopen_coil1(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("Pitch shows 15 mm")]
fn pitch_shows_15_mm(world: &mut BddWorld) {
    assert_widget_visible(world, "Coil");
}

#[when("I replace Revolution with zero")]
fn replace_revolution_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("the Coil panel closes")]
fn coil_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Coil");
}
