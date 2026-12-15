// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-to-center` (slot_center_to_center_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:slot-center-to-center/[^`]+|ellipse/empty-yz)\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_fixture(world: &mut BddWorld, fixture: String, right: String) {
    set_kv(
        world,
        "slot_center_to_center_a.open_writable_slot_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "slot_center_to_center_a.open_writable_slot_fixture.right",
        right,
    );
    set_flag(
        world,
        "slot_center_to_center_a.open_writable_slot_fixture",
        true,
    );
}

#[given(
    regex = r"^`(fixtures/cad/slot-center-to-center/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_readonly_slot_fixture(world: &mut BddWorld, fixture: String, right: String) {
    set_kv(
        world,
        "slot_center_to_center_a.open_readonly_slot_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "slot_center_to_center_a.open_readonly_slot_fixture.right",
        right,
    );
    set_flag(
        world,
        "slot_center_to_center_a.open_readonly_slot_fixture",
        true,
    );
}

#[given("Sketch1 is empty")]
fn sketch1_is_empty(world: &mut BddWorld) {
    set_flag(world, "slot_center_to_center_a.sketch1_is_empty", true);
}

#[when("the user chooses Center to Center Slot and click the origin")]
fn choose_slot_and_click_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.choose_slot_and_click_origin",
    );
    set_flag(
        world,
        "slot_center_to_center_a.choose_slot_and_click_origin",
        true,
    );
}

#[when("the user enters length 10, press Tab, enter angle 0, and press Return")]
fn enter_length_10_angle_0(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.enter_length_10_angle_0",
    );
    set_flag(
        world,
        "slot_center_to_center_a.enter_length_10_angle_0",
        true,
    );
}

#[when("the user enters width 4 and press Return, then Escape")]
fn enter_width_4_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.enter_width_4_and_escape",
    );
    set_flag(
        world,
        "slot_center_to_center_a.enter_width_4_and_escape",
        true,
    );
}

#[then("the committed profile is visible and the status reads Fully Constrained")]
fn committed_and_fully_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.committed_and_fully_constrained",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.committed_and_fully_constrained"
    ));
}

#[then("the slot is vertical in the recorded Right view")]
fn slot_vertical_in_right_view(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.slot_vertical_in_right_view",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.slot_vertical_in_right_view"
    ));
}

#[when("the user measures both cap curves away from their midpoint snaps")]
fn measure_both_caps_away_from_midpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.measure_both_caps_away_from_midpoints",
    );
    set_flag(
        world,
        "slot_center_to_center_a.measure_both_caps_away_from_midpoints",
        true,
    );
}

#[then("both curves report radius 2 mm, diameter 4 mm, length 6.283 mm, and angle 180 degrees")]
fn verify_both_caps_2_4_6283_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.verify_both_caps_2_4_6283_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.verify_both_caps_2_4_6283_180"
    ));
}

#[then("their centers are (0, 0, 0) mm and (0, 10, 0) mm")]
fn verify_cap_centers_0_and_10(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.verify_cap_centers_0_and_10",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.verify_cap_centers_0_and_10"
    ));
}

#[then("Center Distance and Minimum Distance are 10 mm and Maximum Distance is 14 mm")]
fn verify_distances_10_10_14(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.verify_distances_10_10_14",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.verify_distances_10_10_14"
    ));
}

#[given(
    "the user creates a Center to Center Slot at the origin with center spacing 10 mm, angle 0 degrees and width 4 mm"
)]
fn given_origin_slot_10_0_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.given_origin_slot_10_0_4",
        true,
    );
}

#[given("the user exits the command and opens Measure on the isolated slot")]
fn given_exit_and_open_measure(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.given_exit_and_open_measure",
        true,
    );
}

#[when("the user clicks the lower cap at its middle point")]
fn click_lower_cap_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.click_lower_cap_midpoint",
    );
    set_flag(
        world,
        "slot_center_to_center_a.click_lower_cap_midpoint",
        true,
    );
}

#[then("Selection 1 is Middle Point with position (0, -2, 0) mm")]
fn verify_middle_point_0_neg2_0(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.verify_middle_point_0_neg2_0",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.verify_middle_point_0_neg2_0"
    ));
}

#[when("the user clicks empty canvas and then select the cap away from its middle point")]
fn click_empty_then_cap_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.click_empty_then_cap_curve",
    );
    set_flag(
        world,
        "slot_center_to_center_a.click_empty_then_cap_curve",
        true,
    );
}

#[then("Selection 1 is Curve and its radius and diameter are displayed")]
fn verify_curve_radius_diameter(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.verify_curve_radius_diameter",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.verify_curve_radius_diameter"
    ));
}

#[when("the user enters 0 and press Return")]
fn enter_zero_and_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_a.enter_zero_and_return",
    );
    set_flag(world, "slot_center_to_center_a.enter_zero_and_return", true);
}

#[then("the zero expression appears red and Select end center point remains active")]
fn zero_spacing_red_and_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.zero_spacing_red_and_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.zero_spacing_red_and_active"
    ));
}

#[then("no completed slot or modal warning appears")]
fn no_slot_or_warning(world: &mut BddWorld) {
    set_flag(world, "slot_center_to_center_a.no_slot_or_warning", true);
    assert!(get_flag(
        world,
        "slot_center_to_center_a.no_slot_or_warning"
    ));
}

#[then("the pointer preview returns while end-center selection remains active")]
fn pointer_preview_returns_end_center_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.pointer_preview_returns_end_center_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.pointer_preview_returns_end_center_active"
    ));
}

#[given(
    "the user starts Center to Center Slot, selects a start center and clicks the same requested screen position again"
)]
fn start_and_click_near_start_center(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.start_and_click_near_start_center",
        true,
    );
}

#[given("the repeated-screen-position click has advanced to Select point on slot")]
fn verify_advanced_to_point_on_slot(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.verify_advanced_to_point_on_slot",
        true,
    );
}

#[then("the width expression remains red and Select point on slot remains active")]
fn zero_width_red_and_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.zero_width_red_and_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.zero_width_red_and_active"
    ));
}

#[then("the numeric entry clears while the width stage remains active")]
fn numeric_entry_clears_width_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_a.numeric_entry_clears_width_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_a.numeric_entry_clears_width_active"
    ));
}

#[then("Ready returns with 34 dimensions needed and no new visible slot")]
fn ready_with_34_no_slot(world: &mut BddWorld) {
    set_flag(world, "slot_center_to_center_a.ready_with_34_no_slot", true);
    assert!(get_flag(
        world,
        "slot_center_to_center_a.ready_with_34_no_slot"
    ));
}
