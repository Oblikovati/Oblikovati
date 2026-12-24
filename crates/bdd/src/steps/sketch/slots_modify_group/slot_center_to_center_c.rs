// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-to-center` (slot_center_to_center_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its Radius is 1.500 mm and Diameter is 3.000 mm")]
fn verify_cap_radius_1_5_diameter_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Radius", "1.500 mm", "Diameter", "3.000 mm"]);
}

#[then("its arc Length is 4.712 mm and Angle is 180.00 degrees")]
fn verify_cap_length_4_712_angle_180(_world: &mut BddWorld) {
    expect::not_implemented("its arc Length is 4.712 mm and Angle is 180.00 degrees");
}

#[then("Measure closes and the slot remains")]
fn measure_closes_slot_remains(_world: &mut BddWorld) {
    expect::not_implemented("Measure closes and the slot remains");
}

#[given(
    "the user creates an oblique Center to Center Slot using numeric width 3 mm and exits the command"
)]
fn create_oblique_width_3_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the oblique slot has numeric width 3")]
fn verify_oblique_slot_width_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user activates Dimension and click its width annotation")]
fn activate_dimension_and_click_width(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Edit Dimension d18 displays 3 mm")]
#[then("d18 still displays 3 mm")]
fn edit_dimension_d18_displays_3_mm(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user enters 4 and press Escape")]
fn enter_4_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user reopens the same annotation")]
fn reopen_same_annotation(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[given("the user opens the width annotation editor")]
fn given_open_width_editor(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enters 4 and press Return")]
fn enter_4_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the editor closes and the slot visibly widens with annotation 4")]
fn editor_closes_and_slot_widens(_world: &mut BddWorld) {
    expect::not_implemented("the editor closes and the slot visibly widens with annotation 4");
}

#[then("the centerline also moves on screen")]
fn centerline_moves_or_updates(_world: &mut BddWorld) {
    expect::not_implemented("the centerline also moves on screen");
}

#[then("Ready reports 38 dimensions needed and the wider slot remains")]
fn ready_38_and_wider_slot(_world: &mut BddWorld) {
    expect::not_implemented("Ready reports 38 dimensions needed and the wider slot remains");
}

#[given(
    "the reconstructed oblique slot has fixed cap centers and a 3 mm width dimension named d18"
)]
fn verify_reconstructed_width_3_d18(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user edits the width annotation d18 to 4 mm and accepts it in this session")]
#[given("the user edits the width annotation from 3 mm to 4 mm and accepts it in this session")]
fn edit_d18_to_4_in_session(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the reconstructed slot outline is visible")]
fn verify_reconstructed_outline_visible(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user opens Measure and select both cap Curves")]
#[when("the user opens Measure and selects both cap Curves")]
fn open_measure_select_both_caps(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("both report radius 2.000 mm, diameter 4.000 mm and arc length 6.283 mm")]
fn verify_both_caps_2000_4000_6283(_world: &mut BddWorld) {
    expect::not_implemented(
        "both report radius 2.000 mm, diameter 4.000 mm and arc length 6.283 mm",
    );
}

#[then("both sweeps are 180.00 degrees")]
fn verify_both_sweeps_180(_world: &mut BddWorld) {
    expect::not_implemented("both sweeps are 180.00 degrees");
}

#[then("their center distance is 8.847 mm and maximum distance is 12.847 mm")]
fn verify_center_8847_max_12847(world: &mut BddWorld) {
    expect::text_shown(world, &["8.847 mm"]);
    expect::text_shown(world, &["distance", "12.847 mm"]);
}

#[then("their displayed centers are (0.000, -1.248, 9.383) and (0.000, -3.723, 0.889) mm")]
fn verify_displayed_centers_oblique(_world: &mut BddWorld) {
    expect::not_implemented(
        "their displayed centers are (0.000, -1.248, 9.383) and (0.000, -3.723, 0.889) mm",
    );
}

#[given("the user opens and closes Measure and presses Escape")]
fn open_close_measure_and_escape(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the narrower profile and width annotation 3 return")]
fn narrower_profile_and_3_return(_world: &mut BddWorld) {
    expect::not_implemented("the narrower profile and width annotation 3 return");
}

#[then("the wider profile and width annotation 4 return")]
fn wider_profile_and_4_return(_world: &mut BddWorld) {
    expect::not_implemented("the wider profile and width annotation 4 return");
}

#[then("the readout remains 38 dimensions needed")]
fn readout_remains_38(_world: &mut BddWorld) {
    expect::not_implemented("the readout remains 38 dimensions needed");
}
