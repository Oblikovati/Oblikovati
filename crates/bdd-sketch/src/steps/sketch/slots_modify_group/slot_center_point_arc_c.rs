// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_c) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        measure_tool,
        primitives_group::{rect_measure, rect_tool},
    },
    common, slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the command requests the center of another center arc")]
fn command_requests_center_of_another_arc(world: &mut BddWorld) {
    expect::status(world, &["Select center of center arc"]);
}

#[when("the user presses Escape then Ctrl+Z")]
fn press_escape_then_ctrl_z(world: &mut BddWorld) {
    slot_tool::leave(world);
    common::undo_step(world);
}

#[then("the new slot and annotation disappear and the baseline state returns")]
fn new_slot_disappears_baseline_returns(world: &mut BddWorld) {
    slot_variants::no_new_arcs(world);
    annotation::absent(world, "3");
    slot_tool::needs_as_before(world);
}

#[then("the same slot and annotation reappear")]
fn same_slot_and_annotation_reappear(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    slot_variants::arc_slot_is_wide(world, 3.0);
    annotation::shown(world, &["3"]);
}

#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 3 mm"
)]
fn created_arc_slot_10_10_20_10_10_20_w3(world: &mut BddWorld) {
    slot_variants::draw_center_point_arc_slot_at(world, [1.0, 1.0], [2.0, 1.0], [1.0, 2.0], "3");
    slot_tool::leave(world);
}

#[when("the user opens Measure and select either semicircular cap curve")]
fn open_measure_select_cap_curve(world: &mut BddWorld) {
    slot_variants::measure_arc_slot_caps(world, 1);
}

#[then("radius is 1.500 mm and diameter is 3.000 mm")]
fn radius_1_5_diameter_3(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 1.500 mm", "Diameter 3.000 mm"]);
}

#[then("length is 4.712 mm and angle is 180.00 degrees at displayed precision")]
fn length_4_712_angle_180(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 4.712 mm", "Angle 180.00 deg"]);
}

#[then("the measured diameter matches the entered width")]
fn measured_diameter_matches_entered_width(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 3.000 mm"]);
}

#[when("the user closes Measure")]
fn user_closes_measure(world: &mut BddWorld) {
    measure_tool::close(world);
}

#[then("the slot remains unchanged in the sketch")]
fn slot_remains_unchanged(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    slot_variants::arc_slot_is_wide(world, 3.0);
}

#[given("the user starts Center Point Arc Slot and selects the center of the center arc")]
fn start_arc_slot_and_select_center(world: &mut BddWorld) {
    slot_variants::start_center_point_arc_slot(world);
    slot_variants::click_cpa_center(world, [1.0, 1.0]);
}

#[when("the user types radius 0 and press Return")]
fn type_radius_0_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the radius expression remains red")]
fn radius_expression_remains_red(world: &mut BddWorld) {
    rect_tool::typed_zero_is_red(world, "Radius");
}

#[then("Select start point of center arc remains active")]
fn select_start_point_remains_active(world: &mut BddWorld) {
    expect::status(world, &["Select start point of center arc"]);
}

#[then("no profile has been committed")]
fn no_profile_committed(world: &mut BddWorld) {
    slot_variants::no_new_arcs(world);
}

#[then("no modal error is shown")]
fn no_modal_error_shown(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Center Point Arc Slot"]);
}

#[given("the 1700 by 1012 pixel application window has empty sketch canvas at (1100, 300)")]
fn window_has_empty_canvas_at_1100_300(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the user starts Center Point Arc Slot, clicks the center at (1100, 300) and enters zero radius"
)]
fn start_click_1100_300_enter_zero_radius(world: &mut BddWorld) {
    slot_variants::start_center_point_arc_slot(world);
    slot_variants::click_cpa_center(world, [1.0, 1.0]);
    rect_tool::keys(world, &["0", "Return"]);
}

#[given(
    "the pointer remains at that center while the user enters the following values with the keyboard"
)]
fn pointer_remains_at_center(world: &mut BddWorld) {
    expect::status(world, &["Select start point of center arc"]);
}

#[given("radius zero is rejected after selecting the center")]
fn radius_zero_rejected(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Radius", "Select start point of center arc");
}

#[when("the user presses Ctrl+A, replace it with 4 and press Tab")]
fn ctrl_a_replace_4_tab(world: &mut BddWorld) {
    common::press_ctrl(world, 'a');
    rect_tool::keys(world, &["4", "Tab"]);
}

#[then("the radius is locked at 4.000 mm and the start-direction field is focused")]
fn radius_locked_4_start_dir_focused(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Radius", "4"), "Angle");
}

#[when("the user types start direction 0 and press Return")]
fn type_start_dir_0_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("Select end point of center arc is active with angular input")]
fn select_end_point_active_angular(world: &mut BddWorld) {
    expect::status(world, &["Select end point of center arc"]);
    expect::text_shown(world, &["Sweep"]);
}
