// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_b) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::annotation, format_text_group::precise_tool, measure_tool,
        primitives_group::rect_tool,
    },
    common, slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user edits the width dimension from 3 mm to 4 mm, then edits the longitudinal dimension from 3 mm to 4 mm in this session"
)]
fn edit_width_and_longitudinal_in_session(world: &mut BddWorld) {
    slot_variants::open_last_dimension(world, "3");
    rect_tool::accept(world, "4");
    slot_tool::is_wide(world, 4.0);
    rect_tool::change(world, "3", "4");
    slot_variants::has_center_distance(world, 8.0);
}

#[then("longitudinal 3 and the shorter profile return while width remains 4")]
fn longitudinal_3_shorter_width_4(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    slot_variants::has_center_distance(world, 6.0);
    annotation::shown(world, &["3", "4"]);
}

#[then("longitudinal 4 and the longer profile return while width remains 4")]
fn longitudinal_4_longer_width_4(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    slot_variants::has_center_distance(world, 8.0);
    annotation::shown(world, &["4"]);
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
    slot_variants::draw_center_point_with_width(world, "4");
    slot_tool::leave(world);
}

#[given("the user undoes and redoes the slot creation")]
fn undo_and_redo_slot_creation(world: &mut BddWorld) {
    rect_tool::undo_and_redo(world);
}

#[when("the user opens Measure and select its cap as a Curve away from point snaps")]
fn open_measure_select_cap_away_from_snaps(world: &mut BddWorld) {
    slot_tool::measure_caps(world, 1);
}

#[then("each cap reports radius 2.000 mm and diameter 4.000 mm")]
fn each_cap_reports_radius_2_diameter_4(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Radius 2.000 mm", "Diameter 4.000 mm"]);
}

#[then("Center Distance is 20.000 mm and Maximum Distance is 24.000 mm")]
fn center_20_max_24(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 20.000 mm", "Maximum Distance 24.000 mm"],
    );
}

#[then("Minimum Distance is 20.000 mm")]
fn min_distance_20(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 20.000 mm"]);
}

#[then("each cap reports an arc length of 6.283 mm and angle of 180.00 degrees")]
fn each_cap_reports_length_6283_angle_180(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Length 6.283 mm", "Angle 180.00 deg"]);
}

#[given("the user enables Precise Input, starts Center Point Slot and selects its center")]
fn enable_precise_start_center_slot(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Center Point Slot", "Select center");
    precise_tool::open(world);
    slot_variants::click_first(world, "Select second point");
}

#[given("Precise Input is visible")]
fn precise_input_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
}

#[when("the user opens the toolbar options")]
fn open_toolbar_options(world: &mut BddWorld) {
    common::click_ui(world, "Options");
}

#[then("Precise Input and its triad disappear")]
fn precise_input_and_triad_disappear(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], false);
    expect::text_absent(world, &["Coordinate triad"]);
}

#[then("Select second point remains active with dynamic length and angle inputs")]
fn select_second_point_with_dynamic_inputs(world: &mut BddWorld) {
    expect::status(world, &["Select second point"]);
    expect::text_shown(world, &["Length", "Angle"]);
}

#[when("the user chooses Center Point Slot and select its center, second point and width point")]
fn choose_and_place_center_point_slot(world: &mut BddWorld) {
    slot_variants::draw_center_point(world);
}

#[then("a slot with center construction geometry is committed")]
#[then("the slot and construction geometry remain")]
fn slot_with_center_construction_committed(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
}

#[when("the user selects Slot Center Point and click the center")]
fn select_slot_center_point_and_click_center(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Center Point Slot", "Select center");
    slot_variants::click_first(world, "Select second point");
}

#[given("the user starts Center Point Slot and selects its center")]
fn given_start_center_point_slot_select_center(world: &mut BddWorld) {
    select_slot_center_point_and_click_center(world);
}

#[given("the command requests the second point")]
fn command_requests_second_point(world: &mut BddWorld) {
    expect::status(world, &["Select second point"]);
}
