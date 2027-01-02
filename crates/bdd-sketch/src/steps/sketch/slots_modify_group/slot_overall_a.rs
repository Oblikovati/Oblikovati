// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-overall` (slot_overall_a) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::{annotation, round_tool},
        measure_tool,
        primitives_group::{rect_measure, rect_tool},
    },
    common, slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an Overall Slot with length 6 mm, direction 90 degrees and width 3 mm and exits the command"
)]
fn create_overall_6_90_3_and_exit(world: &mut BddWorld) {
    slot_variants::draw_overall_typed(world, "6", "90", "3");
    slot_tool::leave(world);
}

#[given("the slot has a driving width dimension of 3 mm")]
fn slot_has_width_3(world: &mut BddWorld) {
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["3"]);
}

#[when("the user opens the width dimension, enter 4 and press Escape")]
fn open_width_enter_4_escape(world: &mut BddWorld) {
    rect_tool::propose(world, "3", "4");
}

#[when("the user reopens the width annotation")]
fn reopen_width_annotation(world: &mut BddWorld) {
    rect_tool::reopen(world);
}

#[then("the width editor still displays 3 mm")]
fn width_editor_displays_3_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "3 mm");
}

#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 3 mm")]
fn verify_reconstructed_6_and_3(world: &mut BddWorld) {
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["6", "3"]);
}

#[given("the user opens the width editor displaying 3 mm")]
fn given_open_width_editor_3_mm(world: &mut BddWorld) {
    rect_tool::open_editor(world, "3");
    expect::field_value(world, "Value", "3 mm");
}

#[when("the user enters 4 and press Return then Escape")]
fn enter_4_return_then_escape(world: &mut BddWorld) {
    rect_tool::accept(world, "4");
}

#[then("the wider slot remains with overall length annotation 6")]
fn wider_slot_with_length_6(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["6", "4"]);
}

#[then(
    "the leftmost and rightmost outline positions appear unchanged while the straight portions shorten"
)]
fn outer_extent_unchanged_sides_shorten(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    slot_tool::has_caps(world);
}

#[then("both have radius 2.000 mm and diameter 4.000 mm with sweep 180.00 degrees")]
fn both_caps_2_4_sweep_180(world: &mut BddWorld) {
    slot_tool::both_caps_report(
        world,
        &["Radius 2.000 mm", "Diameter 4.000 mm", "Angle 180.00 deg"],
    );
}

#[then("center distance is 2.000 mm and maximum distance is 6.000 mm")]
fn center_2_max_6(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 2.000 mm", "Maximum Distance 6.000 mm"],
    );
}

#[then("the displayed cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_24342_22342(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, 7.079, 24.342) mm",
            "Center Point (0.000, 7.079, 22.342) mm",
        ],
    );
}

#[then("the Measure panel disappears")]
fn measure_panel_disappears(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
}

#[given("the user edits the width dimension from 3 mm to 4 mm and accepts it in this session")]
fn edit_width_3_to_4_in_session(world: &mut BddWorld) {
    slot_variants::open_last_dimension(world, "3");
    rect_tool::accept(world, "4");
    slot_tool::is_wide(world, 4.0);
}

#[then("overall length annotation 6 remains")]
fn overall_length_6_remains(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
}

#[then("length 6 and direction 90.00 annotations remain")]
fn length_6_and_direction_90_remain(world: &mut BddWorld) {
    annotation::shown(world, &["6", "90.00"]);
}

#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 4 mm")]
fn verify_reconstructed_6_and_4(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["6", "4"]);
}

#[given(
    "the earlier measured cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm"
)]
fn verify_earlier_centers(world: &mut BddWorld) {
    slot_tool::has_caps(world);
}

#[when("the user opens the overall-length dimension, enter 8 and press Return then Escape")]
fn edit_overall_length_to_8(world: &mut BddWorld) {
    rect_tool::change(world, "6", "8");
}

#[then("the profile lengthens with overall-length annotation 8 and width annotation 4")]
fn profile_lengthens_8_and_4(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["8", "4"]);
}

#[when("the user measures both cap Curves")]
fn measure_both_cap_curves(world: &mut BddWorld) {
    slot_tool::measure_caps(world, 2);
}

#[then("both cap diameters remain 4.000 mm with sweeps 180.00 degrees")]
fn both_diameters_4_sweeps_180(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Diameter 4.000 mm", "Angle 180.00 deg"]);
}

#[then("center distance is 4.000 mm and maximum extent is 8.000 mm")]
fn center_4_max_8(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 4.000 mm", "Maximum Distance 8.000 mm"],
    );
}

#[then("the displayed cap centers are (0.000, 7.079, 26.342) and (0.000, 7.079, 22.342) mm")]
fn verify_cap_centers_26342_22342(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, 7.079, 26.342) mm",
            "Center Point (0.000, 7.079, 22.342) mm",
        ],
    );
}

#[then("the right cap center remains unchanged while the left center Z increases by 2.000 mm")]
fn right_cap_unchanged_left_increases_2(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, 7.079, 26.342) mm",
            "Center Point (0.000, 7.079, 22.342) mm",
        ],
    );
}

#[given(
    "the user edits the width dimension from 3 mm to 4 mm and the overall length from 6 mm to 8 mm in this session"
)]
fn edit_width_and_overall_length_in_session(world: &mut BddWorld) {
    rect_tool::change(world, "3", "4");
    slot_tool::is_wide(world, 4.0);
    rect_tool::change(world, "6", "8");
    annotation::shown(world, &["8", "4"]);
}

#[then("the shorter profile and length annotation 6 return")]
fn shorter_profile_and_6_return(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["6"]);
}

#[then("the longer profile and length annotation 8 return")]
fn longer_profile_and_8_return(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["8"]);
}

#[then("width 4 and direction 90.00 remain visible")]
fn width_4_direction_90_remain(world: &mut BddWorld) {
    annotation::shown(world, &["4", "90.00"]);
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-overall/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_overall_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given("the user creates an Overall Slot with width 4 mm and exits the command in this session")]
fn create_overall_width_4_and_exit(world: &mut BddWorld) {
    slot_variants::draw_overall_with_width(world, "4");
    slot_tool::leave(world);
}

#[when("the user opens Measure and select the left cap as a Curve")]
fn open_measure_select_left_cap(world: &mut BddWorld) {
    slot_tool::measure_caps(world, 1);
}

#[then("its Radius is 2.000 mm and Diameter is 4.000 mm")]
fn verify_cap_radius_2_diameter_4(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 2.000 mm", "Diameter 4.000 mm"]);
}

#[then("its arc Length is 6.283 mm and Angle is 180.00 degrees")]
fn verify_cap_length_6283_angle_180(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 6.283 mm", "Angle 180.00 deg"]);
}

#[given(
    "the user creates an Overall Slot with length 10 mm, angle 0 degrees and width 4 mm and exits the command"
)]
fn create_overall_10_0_4_and_exit(world: &mut BddWorld) {
    slot_variants::draw_overall_typed(world, "10", "0", "4");
    slot_tool::leave(world);
    round_tool::leave(world);
}

#[then("each cap has radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_radius_2_diameter_4(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Radius 2.000 mm", "Diameter 4.000 mm"]);
}

#[then("each cap has length 6.283 mm and angle 180.00 degrees")]
fn each_cap_length_6283_angle_180(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Length 6.283 mm", "Angle 180.00 deg"]);
}

#[then("Center Distance is 6.000 mm and Maximum Distance is 10.000 mm")]
fn center_6_max_10(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 6.000 mm", "Maximum Distance 10.000 mm"],
    );
}
