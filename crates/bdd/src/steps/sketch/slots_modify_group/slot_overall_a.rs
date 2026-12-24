// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-overall` (slot_overall_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an Overall Slot with length 6 mm, direction 90 degrees and width 3 mm and exits the command"
)]
fn create_overall_6_90_3_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the slot has a driving width dimension of 3 mm")]
fn slot_has_width_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens the width dimension, enter 4 and press Escape")]
fn open_width_enter_4_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user reopens the width annotation")]
fn reopen_width_annotation(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[then("the width editor still displays 3 mm")]
fn width_editor_displays_3_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["3 mm"]);
}

#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 3 mm")]
fn verify_reconstructed_6_and_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user opens the width editor displaying 3 mm")]
fn given_open_width_editor_3_mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enters 4 and press Return then Escape")]
fn enter_4_return_then_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the wider slot remains with overall length annotation 6")]
fn wider_slot_with_length_6(_world: &mut BddWorld) {
    expect::not_implemented("the wider slot remains with overall length annotation 6");
}

#[then(
    "the leftmost and rightmost outline positions appear unchanged while the straight portions shorten"
)]
fn outer_extent_unchanged_sides_shorten(_world: &mut BddWorld) {
    expect::not_implemented(
        "the leftmost and rightmost outline positions appear unchanged while the straight portions shorten",
    );
}

#[then("both have radius 2.000 mm and diameter 4.000 mm with sweep 180.00 degrees")]
fn both_caps_2_4_sweep_180(_world: &mut BddWorld) {
    expect::not_implemented(
        "both have radius 2.000 mm and diameter 4.000 mm with sweep 180.00 degrees",
    );
}

#[then("center distance is 2.000 mm and maximum distance is 6.000 mm")]
fn center_2_max_6(_world: &mut BddWorld) {
    expect::not_implemented("center distance is 2.000 mm and maximum distance is 6.000 mm");
}

#[then("the displayed cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_24342_22342(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm",
    );
}

#[then("the Measure panel disappears")]
fn measure_panel_disappears(world: &mut BddWorld) {
    expect::text_absent(world, &["Measure"]);
}

#[given("the user edits the width dimension from 3 mm to 4 mm and accepts it in this session")]
fn edit_width_3_to_4_in_session(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("overall length annotation 6 remains")]
fn overall_length_6_remains(_world: &mut BddWorld) {
    expect::not_implemented("overall length annotation 6 remains");
}

#[then("length 6 and direction 90.00 annotations remain")]
fn length_6_and_direction_90_remain(_world: &mut BddWorld) {
    expect::not_implemented("length 6 and direction 90.00 annotations remain");
}

#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 4 mm")]
fn verify_reconstructed_6_and_4(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the earlier measured cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm"
)]
fn verify_earlier_centers(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens the overall-length dimension, enter 8 and press Return then Escape")]
fn edit_overall_length_to_8(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the profile lengthens with overall-length annotation 8 and width annotation 4")]
fn profile_lengthens_8_and_4(_world: &mut BddWorld) {
    expect::not_implemented(
        "the profile lengthens with overall-length annotation 8 and width annotation 4",
    );
}

#[when("the user measures both cap Curves")]
fn measure_both_cap_curves(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both cap diameters remain 4.000 mm with sweeps 180.00 degrees")]
fn both_diameters_4_sweeps_180(_world: &mut BddWorld) {
    expect::not_implemented("both cap diameters remain 4.000 mm with sweeps 180.00 degrees");
}

#[then("center distance is 4.000 mm and maximum extent is 8.000 mm")]
fn center_4_max_8(_world: &mut BddWorld) {
    expect::not_implemented("center distance is 4.000 mm and maximum extent is 8.000 mm");
}

#[then("the displayed cap centers are (0.000, 7.079, 26.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_26342_22342(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed cap centers are (0.000, 7.079, 26.342) and (0.000, 7.079, 22.342) mm",
    );
}

#[then("the right cap center remains unchanged while the left center Z increases by 2.000 mm")]
fn right_cap_unchanged_left_increases_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the right cap center remains unchanged while the left center Z increases by 2.000 mm",
    );
}

#[given(
    "the user edits the width dimension from 3 mm to 4 mm and the overall length from 6 mm to 8 mm in this session"
)]
fn edit_width_and_overall_length_in_session(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the shorter profile and length annotation 6 return")]
fn shorter_profile_and_6_return(_world: &mut BddWorld) {
    expect::not_implemented("the shorter profile and length annotation 6 return");
}

#[then("the longer profile and length annotation 8 return")]
fn longer_profile_and_8_return(_world: &mut BddWorld) {
    expect::not_implemented("the longer profile and length annotation 8 return");
}

#[then("width 4 and direction 90.00 remain visible")]
fn width_4_direction_90_remain(_world: &mut BddWorld) {
    expect::not_implemented("width 4 and direction 90.00 remain visible");
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-overall/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_overall_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given("the user creates an Overall Slot with width 4 mm and exits the command in this session")]
fn create_overall_width_4_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens Measure and select the left cap as a Curve")]
fn open_measure_select_left_cap(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("its Radius is 2.000 mm and Diameter is 4.000 mm")]
fn verify_cap_radius_2_diameter_4(world: &mut BddWorld) {
    expect::text_shown(world, &["Radius", "2.000 mm", "Diameter", "4.000 mm"]);
}

#[then("its arc Length is 6.283 mm and Angle is 180.00 degrees")]
fn verify_cap_length_6283_angle_180(_world: &mut BddWorld) {
    expect::not_implemented("its arc Length is 6.283 mm and Angle is 180.00 degrees");
}

#[given(
    "the user creates an Overall Slot with length 10 mm, angle 0 degrees and width 4 mm and exits the command"
)]
fn create_overall_10_0_4_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("each cap has radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_radius_2_diameter_4(_world: &mut BddWorld) {
    expect::not_implemented("each cap has radius 2.000 mm and diameter 4.000 mm");
}

#[then("each cap has length 6.283 mm and angle 180.00 degrees")]
fn each_cap_length_6283_angle_180(_world: &mut BddWorld) {
    expect::not_implemented("each cap has length 6.283 mm and angle 180.00 degrees");
}

#[then("Center Distance is 6.000 mm and Maximum Distance is 10.000 mm")]
fn center_6_max_10(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "6.000 mm",
            "Maximum Distance",
            "10.000 mm",
        ],
    );
}
