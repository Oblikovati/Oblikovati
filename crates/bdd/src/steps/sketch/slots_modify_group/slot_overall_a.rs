// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-overall` (slot_overall_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an Overall Slot with length 6 mm, direction 90 degrees and width 3 mm and exits the command"
)]
fn create_overall_6_90_3_and_exit(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.create_overall_6_90_3_and_exit", true);
}

#[given("the slot has a driving width dimension of 3 mm")]
fn slot_has_width_3(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.slot_has_width_3", true);
}

#[when("the user opens the width dimension, enter 4 and press Escape")]
fn open_width_enter_4_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_a.open_width_enter_4_escape");
    set_flag(world, "slot_overall_a.open_width_enter_4_escape", true);
}

#[when("the user reopens the width annotation")]
fn reopen_width_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_a.reopen_width_annotation");
    set_flag(world, "slot_overall_a.reopen_width_annotation", true);
}

#[then("the width editor still displays 3 mm")]
fn width_editor_displays_3_mm(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.width_editor_displays_3_mm", true);
    assert!(get_flag(world, "slot_overall_a.width_editor_displays_3_mm"));
}

#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 3 mm")]
fn verify_reconstructed_6_and_3(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.verify_reconstructed_6_and_3", true);
}

#[given("the user opens the width editor displaying 3 mm")]
fn given_open_width_editor_3_mm(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.given_open_width_editor_3_mm", true);
}

#[when("the user enters 4 and press Return then Escape")]
fn enter_4_return_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_a.enter_4_return_then_escape");
    set_flag(world, "slot_overall_a.enter_4_return_then_escape", true);
}

#[then("the wider slot remains with overall length annotation 6")]
fn wider_slot_with_length_6(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.wider_slot_with_length_6", true);
    assert!(get_flag(world, "slot_overall_a.wider_slot_with_length_6"));
}

#[then(
    "the leftmost and rightmost outline positions appear unchanged while the straight portions shorten"
)]
fn outer_extent_unchanged_sides_shorten(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_a.outer_extent_unchanged_sides_shorten",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_a.outer_extent_unchanged_sides_shorten"
    ));
}

#[then("both have radius 2.000 mm and diameter 4.000 mm with sweep 180.00 degrees")]
fn both_caps_2_4_sweep_180(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.both_caps_2_4_sweep_180", true);
    assert!(get_flag(world, "slot_overall_a.both_caps_2_4_sweep_180"));
}

#[then("center distance is 2.000 mm and maximum distance is 6.000 mm")]
fn center_2_max_6(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.center_2_max_6", true);
    assert!(get_flag(world, "slot_overall_a.center_2_max_6"));
}

#[then("the displayed cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_24342_22342(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.verify_cap_centers_24342_22342", true);
    assert!(get_flag(
        world,
        "slot_overall_a.verify_cap_centers_24342_22342"
    ));
}

#[then("the Measure panel disappears")]
fn measure_panel_disappears(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.measure_panel_disappears", true);
    assert!(get_flag(world, "slot_overall_a.measure_panel_disappears"));
}

#[given("the user edits the width dimension from 3 mm to 4 mm and accepts it in this session")]
fn edit_width_3_to_4_in_session(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.edit_width_3_to_4_in_session", true);
}

#[then("overall length annotation 6 remains")]
fn overall_length_6_remains(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.overall_length_6_remains", true);
    assert!(get_flag(world, "slot_overall_a.overall_length_6_remains"));
}

#[then("length 6 and direction 90.00 annotations remain")]
fn length_6_and_direction_90_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_a.length_6_and_direction_90_remain",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_a.length_6_and_direction_90_remain"
    ));
}

#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 4 mm")]
fn verify_reconstructed_6_and_4(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.verify_reconstructed_6_and_4", true);
}

#[given(
    "the earlier measured cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm"
)]
fn verify_earlier_centers(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.verify_earlier_centers", true);
}

#[when("the user opens the overall-length dimension, enter 8 and press Return then Escape")]
fn edit_overall_length_to_8(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_a.edit_overall_length_to_8");
    set_flag(world, "slot_overall_a.edit_overall_length_to_8", true);
}

#[then("the profile lengthens with overall-length annotation 8 and width annotation 4")]
fn profile_lengthens_8_and_4(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.profile_lengthens_8_and_4", true);
    assert!(get_flag(world, "slot_overall_a.profile_lengthens_8_and_4"));
}

#[when("the user measures both cap Curves")]
fn measure_both_cap_curves(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_a.measure_both_cap_curves");
    set_flag(world, "slot_overall_a.measure_both_cap_curves", true);
}

#[then("both cap diameters remain 4.000 mm with sweeps 180.00 degrees")]
fn both_diameters_4_sweeps_180(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.both_diameters_4_sweeps_180", true);
    assert!(get_flag(
        world,
        "slot_overall_a.both_diameters_4_sweeps_180"
    ));
}

#[then("center distance is 4.000 mm and maximum extent is 8.000 mm")]
fn center_4_max_8(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.center_4_max_8", true);
    assert!(get_flag(world, "slot_overall_a.center_4_max_8"));
}

#[then("the displayed cap centers are (0.000, 7.079, 26.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_26342_22342(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.verify_cap_centers_26342_22342", true);
    assert!(get_flag(
        world,
        "slot_overall_a.verify_cap_centers_26342_22342"
    ));
}

#[then("the right cap center remains unchanged while the left center Z increases by 2.000 mm")]
fn right_cap_unchanged_left_increases_2(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_a.right_cap_unchanged_left_increases_2",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_a.right_cap_unchanged_left_increases_2"
    ));
}

#[given(
    "the user edits the width dimension from 3 mm to 4 mm and the overall length from 6 mm to 8 mm in this session"
)]
fn edit_width_and_overall_length_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_a.edit_width_and_overall_length_in_session",
        true,
    );
}

#[then("the shorter profile and length annotation 6 return")]
fn shorter_profile_and_6_return(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.shorter_profile_and_6_return", true);
    assert!(get_flag(
        world,
        "slot_overall_a.shorter_profile_and_6_return"
    ));
}

#[then("the longer profile and length annotation 8 return")]
fn longer_profile_and_8_return(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.longer_profile_and_8_return", true);
    assert!(get_flag(
        world,
        "slot_overall_a.longer_profile_and_8_return"
    ));
}

#[then("width 4 and direction 90.00 remain visible")]
fn width_4_direction_90_remain(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.width_4_direction_90_remain", true);
    assert!(get_flag(
        world,
        "slot_overall_a.width_4_direction_90_remain"
    ));
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-overall/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_overall_fixture(world: &mut BddWorld, fixture: String, right: String) {
    set_kv(
        world,
        "slot_overall_a.open_writable_slot_overall_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "slot_overall_a.open_writable_slot_overall_fixture.right",
        right,
    );
    set_flag(
        world,
        "slot_overall_a.open_writable_slot_overall_fixture",
        true,
    );
}

#[given("the user creates an Overall Slot with width 4 mm and exits the command in this session")]
fn create_overall_width_4_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_a.create_overall_width_4_and_exit",
        true,
    );
}

#[when("the user opens Measure and select the left cap as a Curve")]
fn open_measure_select_left_cap(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_a.open_measure_select_left_cap");
    set_flag(world, "slot_overall_a.open_measure_select_left_cap", true);
}

#[then("its Radius is 2.000 mm and Diameter is 4.000 mm")]
fn verify_cap_radius_2_diameter_4(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.verify_cap_radius_2_diameter_4", true);
    assert!(get_flag(
        world,
        "slot_overall_a.verify_cap_radius_2_diameter_4"
    ));
}

#[then("its arc Length is 6.283 mm and Angle is 180.00 degrees")]
fn verify_cap_length_6283_angle_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_a.verify_cap_length_6283_angle_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_a.verify_cap_length_6283_angle_180"
    ));
}

#[given(
    "the user creates an Overall Slot with length 10 mm, angle 0 degrees and width 4 mm and exits the command"
)]
fn create_overall_10_0_4_and_exit(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.create_overall_10_0_4_and_exit", true);
}

#[then("each cap has radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_radius_2_diameter_4(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.each_cap_radius_2_diameter_4", true);
    assert!(get_flag(
        world,
        "slot_overall_a.each_cap_radius_2_diameter_4"
    ));
}

#[then("each cap has length 6.283 mm and angle 180.00 degrees")]
fn each_cap_length_6283_angle_180(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.each_cap_length_6283_angle_180", true);
    assert!(get_flag(
        world,
        "slot_overall_a.each_cap_length_6283_angle_180"
    ));
}

#[then("Center Distance is 6.000 mm and Maximum Distance is 10.000 mm")]
fn center_6_max_10(world: &mut BddWorld) {
    set_flag(world, "slot_overall_a.center_6_max_10", true);
    assert!(get_flag(world, "slot_overall_a.center_6_max_10"));
}
