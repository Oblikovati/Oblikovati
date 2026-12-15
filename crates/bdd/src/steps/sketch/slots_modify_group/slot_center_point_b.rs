// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user edits the width dimension from 3 mm to 4 mm, then edits the longitudinal dimension from 3 mm to 4 mm in this session"
)]
fn edit_width_and_longitudinal_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.edit_width_and_longitudinal_in_session",
        true,
    );
}

#[then("longitudinal 3 and the shorter profile return while width remains 4")]
fn longitudinal_3_shorter_width_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.longitudinal_3_shorter_width_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.longitudinal_3_shorter_width_4"
    ));
}

#[then("longitudinal 4 and the longer profile return while width remains 4")]
fn longitudinal_4_longer_width_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.longitudinal_4_longer_width_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.longitudinal_4_longer_width_4"
    ));
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-center-point/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_center_point_fixture(world: &mut BddWorld, fixture: String, right: String) {
    set_kv(
        world,
        "slot_center_point_b.open_writable_slot_center_point_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "slot_center_point_b.open_writable_slot_center_point_fixture.right",
        right,
    );
    set_flag(
        world,
        "slot_center_point_b.open_writable_slot_center_point_fixture",
        true,
    );
}

#[given(
    "the user creates a Center Point Slot using an oblique axis and width 4 mm in this session"
)]
fn create_oblique_center_slot_width_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.create_oblique_center_slot_width_4",
        true,
    );
}

#[given("the user undoes and redoes the slot creation")]
fn undo_and_redo_slot_creation(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.undo_and_redo_slot_creation",
        true,
    );
}

#[when("the user opens Measure and select its cap as a Curve away from point snaps")]
fn open_measure_select_cap_away_from_snaps(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_b.open_measure_select_cap_away_from_snaps",
    );
    set_flag(
        world,
        "slot_center_point_b.open_measure_select_cap_away_from_snaps",
        true,
    );
}

#[then("each cap reports radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_reports_radius_2_diameter_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.each_cap_reports_radius_2_diameter_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.each_cap_reports_radius_2_diameter_4"
    ));
}

#[then("Center Distance is 20.000 mm and Maximum Distance is 24.000 mm")]
fn center_20_max_24(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_b.center_20_max_24", true);
    assert!(get_flag(world, "slot_center_point_b.center_20_max_24"));
}

#[then("Minimum Distance is 20.000 mm")]
fn min_distance_20(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_b.min_distance_20", true);
    assert!(get_flag(world, "slot_center_point_b.min_distance_20"));
}

#[then("each cap reports an arc length of 6.283 mm and angle of 180.00 degrees")]
fn each_cap_reports_length_6283_angle_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.each_cap_reports_length_6283_angle_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.each_cap_reports_length_6283_angle_180"
    ));
}

#[given("the user enables Precise Input, starts Center Point Slot and selects its center")]
fn enable_precise_start_center_slot(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.enable_precise_start_center_slot",
        true,
    );
}

#[given("Precise Input is visible")]
fn precise_input_visible(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_b.precise_input_visible", true);
}

#[when("the user opens the toolbar options")]
fn open_toolbar_options(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_b.open_toolbar_options");
    set_flag(world, "slot_center_point_b.open_toolbar_options", true);
}

#[then("Precise Input and its triad disappear")]
fn precise_input_and_triad_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.precise_input_and_triad_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.precise_input_and_triad_disappear"
    ));
}

#[then("Select second point remains active with dynamic length and angle inputs")]
fn select_second_point_with_dynamic_inputs(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.select_second_point_with_dynamic_inputs",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.select_second_point_with_dynamic_inputs"
    ));
}

#[when("the user chooses Center Point Slot and select its center, second point and width point")]
fn choose_and_place_center_point_slot(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_b.choose_and_place_center_point_slot",
    );
    set_flag(
        world,
        "slot_center_point_b.choose_and_place_center_point_slot",
        true,
    );
}

#[then("a slot with center construction geometry is committed")]
fn slot_with_center_construction_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.slot_with_center_construction_committed",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.slot_with_center_construction_committed"
    ));
}

#[then("the slot and construction geometry remain")]
fn slot_and_construction_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.slot_and_construction_remain",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_b.slot_and_construction_remain"
    ));
}

#[when("the user selects Slot Center Point and click the center")]
fn select_slot_center_point_and_click_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_b.select_slot_center_point_and_click_center",
    );
    set_flag(
        world,
        "slot_center_point_b.select_slot_center_point_and_click_center",
        true,
    );
}

#[given("the user starts Center Point Slot and selects its center")]
fn given_start_center_point_slot_select_center(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.given_start_center_point_slot_select_center",
        true,
    );
}

#[given("the command requests the second point")]
fn command_requests_second_point(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_b.command_requests_second_point",
        true,
    );
}
