// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-to-center` (slot_center_to_center_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:slot-center-to-center/[^`]+|ellipse/empty-yz)\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given(
    regex = r"^`(fixtures/cad/slot-center-to-center/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_readonly_slot_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given("Sketch1 is empty")]
fn sketch1_is_empty(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user chooses Center to Center Slot and click the origin")]
fn choose_slot_and_click_origin(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[when("the user enters length 10, press Tab, enter angle 0, and press Return")]
fn enter_length_10_angle_0(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user enters width 4 and press Return, then Escape")]
fn enter_width_4_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the committed profile is visible and the status reads Fully Constrained")]
fn committed_and_fully_constrained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the committed profile is visible and the status reads Fully Constrained",
    );
}

#[then("the slot is vertical in the recorded Right view")]
fn slot_vertical_in_right_view(_world: &mut BddWorld) {
    expect::not_implemented("the slot is vertical in the recorded Right view");
}

#[when("the user measures both cap curves away from their midpoint snaps")]
fn measure_both_caps_away_from_midpoints(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both curves report radius 2 mm, diameter 4 mm, length 6.283 mm, and angle 180 degrees")]
fn verify_both_caps_2_4_6283_180(_world: &mut BddWorld) {
    expect::not_implemented(
        "both curves report radius 2 mm, diameter 4 mm, length 6.283 mm, and angle 180 degrees",
    );
}

#[then("their centers are (0, 0, 0) mm and (0, 10, 0) mm")]
fn verify_cap_centers_0_and_10(_world: &mut BddWorld) {
    expect::not_implemented("their centers are (0, 0, 0) mm and (0, 10, 0) mm");
}

#[then("Center Distance and Minimum Distance are 10 mm and Maximum Distance is 14 mm")]
fn verify_distances_10_10_14(_world: &mut BddWorld) {
    expect::not_implemented(
        "Center Distance and Minimum Distance are 10 mm and Maximum Distance is 14 mm",
    );
}

#[given(
    "the user creates a Center to Center Slot at the origin with center spacing 10 mm, angle 0 degrees and width 4 mm"
)]
fn given_origin_slot_10_0_4(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user exits the command and opens Measure on the isolated slot")]
fn given_exit_and_open_measure(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user clicks the lower cap at its middle point")]
fn click_lower_cap_midpoint(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Selection 1 is Middle Point with position (0, -2, 0) mm")]
fn verify_middle_point_0_neg2_0(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is Middle Point with position (0, -2, 0) mm");
}

#[when("the user clicks empty canvas and then select the cap away from its middle point")]
fn click_empty_then_cap_curve(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("Selection 1 is Curve and its radius and diameter are displayed")]
fn verify_curve_radius_diameter(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is Curve and its radius and diameter are displayed");
}

#[when("the user enters 0 and press Return")]
fn enter_zero_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the zero expression appears red and Select end center point remains active")]
fn zero_spacing_red_and_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "the zero expression appears red and Select end center point remains active",
    );
}

#[then("no completed slot or modal warning appears")]
fn no_slot_or_warning(_world: &mut BddWorld) {
    expect::not_implemented("no completed slot or modal warning appears");
}

#[then("the pointer preview returns while end-center selection remains active")]
fn pointer_preview_returns_end_center_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pointer preview returns while end-center selection remains active",
    );
}

#[given(
    "the user starts Center to Center Slot, selects a start center and clicks the same requested screen position again"
)]
fn start_and_click_near_start_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the repeated-screen-position click has advanced to Select point on slot")]
fn verify_advanced_to_point_on_slot(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the width expression remains red and Select point on slot remains active")]
fn zero_width_red_and_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "the width expression remains red and Select point on slot remains active",
    );
}

#[then("the numeric entry clears while the width stage remains active")]
fn numeric_entry_clears_width_active(_world: &mut BddWorld) {
    expect::not_implemented("the numeric entry clears while the width stage remains active");
}

#[then("Ready returns with 34 dimensions needed and no new visible slot")]
fn ready_with_34_no_slot(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with 34 dimensions needed and no new visible slot");
}
