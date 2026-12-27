// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user edits the width dimension from 3 mm to 4 mm, then edits the longitudinal dimension from 3 mm to 4 mm in this session"
)]
fn edit_width_and_longitudinal_in_session(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("longitudinal 3 and the shorter profile return while width remains 4")]
fn longitudinal_3_shorter_width_4(_world: &mut BddWorld) {
    expect::not_implemented("longitudinal 3 and the shorter profile return while width remains 4");
}

#[then("longitudinal 4 and the longer profile return while width remains 4")]
fn longitudinal_4_longer_width_4(_world: &mut BddWorld) {
    expect::not_implemented("longitudinal 4 and the longer profile return while width remains 4");
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-center-point/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_center_point_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given(
    "the user creates a Center Point Slot using an oblique axis and width 4 mm in this session"
)]
fn create_oblique_center_slot_width_4(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user undoes and redoes the slot creation")]
fn undo_and_redo_slot_creation(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens Measure and select its cap as a Curve away from point snaps")]
fn open_measure_select_cap_away_from_snaps(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("each cap reports radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_reports_radius_2_diameter_4(_world: &mut BddWorld) {
    expect::not_implemented("each cap reports radius 2.000 mm and diameter 4.000 mm");
}

#[then("Center Distance is 20.000 mm and Maximum Distance is 24.000 mm")]
fn center_20_max_24(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "20.000 mm",
            "Maximum Distance",
            "24.000 mm",
        ],
    );
}

#[then("Minimum Distance is 20.000 mm")]
fn min_distance_20(world: &mut BddWorld) {
    expect::text_shown(world, &["Minimum Distance", "20.000 mm"]);
}

#[then("each cap reports an arc length of 6.283 mm and angle of 180.00 degrees")]
fn each_cap_reports_length_6283_angle_180(_world: &mut BddWorld) {
    expect::not_implemented(
        "each cap reports an arc length of 6.283 mm and angle of 180.00 degrees",
    );
}

#[given("the user enables Precise Input, starts Center Point Slot and selects its center")]
fn enable_precise_start_center_slot(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Precise Input is visible")]
fn precise_input_visible(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens the toolbar options")]
fn open_toolbar_options(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[then("Precise Input and its triad disappear")]
fn precise_input_and_triad_disappear(_world: &mut BddWorld) {
    expect::not_implemented("Precise Input and its triad disappear");
}

#[then("Select second point remains active with dynamic length and angle inputs")]
fn select_second_point_with_dynamic_inputs(_world: &mut BddWorld) {
    expect::not_implemented(
        "Select second point remains active with dynamic length and angle inputs",
    );
}

#[when("the user chooses Center Point Slot and select its center, second point and width point")]
fn choose_and_place_center_point_slot(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("a slot with center construction geometry is committed")]
fn slot_with_center_construction_committed(_world: &mut BddWorld) {
    expect::not_implemented("a slot with center construction geometry is committed");
}

#[then("the slot and construction geometry remain")]
fn slot_and_construction_remain(_world: &mut BddWorld) {
    expect::not_implemented("the slot and construction geometry remain");
}

#[when("the user selects Slot Center Point and click the center")]
fn select_slot_center_point_and_click_center(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[given("the user starts Center Point Slot and selects its center")]
fn given_start_center_point_slot_select_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the command requests the second point")]
fn command_requests_second_point(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}
