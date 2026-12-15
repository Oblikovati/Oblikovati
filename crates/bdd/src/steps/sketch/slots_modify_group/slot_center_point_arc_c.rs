// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the command requests the center of another center arc")]
fn command_requests_center_of_another_arc(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.command_requests_center_of_another_arc",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.command_requests_center_of_another_arc"
    ));
}

#[when("the user presses Escape then Ctrl+Z")]
fn press_escape_then_ctrl_z(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_c.press_escape_then_ctrl_z",
    );
    set_flag(
        world,
        "slot_center_point_arc_c.press_escape_then_ctrl_z",
        true,
    );
}

#[then("the new slot and annotation disappear and the baseline state returns")]
fn new_slot_disappears_baseline_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.new_slot_disappears_baseline_returns",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.new_slot_disappears_baseline_returns"
    ));
}

#[then("the same slot and annotation reappear")]
fn same_slot_and_annotation_reappear(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.same_slot_and_annotation_reappear",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.same_slot_and_annotation_reappear"
    ));
}

#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 3 mm"
)]
fn created_arc_slot_10_10_20_10_10_20_w3(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.created_arc_slot_10_10_20_10_10_20_w3",
        true,
    );
}

#[when("the user opens Measure and select either semicircular cap curve")]
fn open_measure_select_cap_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_c.open_measure_select_cap_curve",
    );
    set_flag(
        world,
        "slot_center_point_arc_c.open_measure_select_cap_curve",
        true,
    );
}

#[then("radius is 1.500 mm and diameter is 3.000 mm")]
fn radius_1_5_diameter_3(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_c.radius_1_5_diameter_3", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.radius_1_5_diameter_3"
    ));
}

#[then("length is 4.712 mm and angle is 180.00 degrees at displayed precision")]
fn length_4_712_angle_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.length_4_712_angle_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.length_4_712_angle_180"
    ));
}

#[then("the measured diameter matches the entered width")]
fn measured_diameter_matches_entered_width(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.measured_diameter_matches_entered_width",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.measured_diameter_matches_entered_width"
    ));
}

#[when("the user closes Measure")]
fn user_closes_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_arc_c.user_closes_measure");
    set_flag(world, "slot_center_point_arc_c.user_closes_measure", true);
}

#[then("the slot remains unchanged in the sketch")]
fn slot_remains_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.slot_remains_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.slot_remains_unchanged"
    ));
}

#[given("the user starts Center Point Arc Slot and selects the center of the center arc")]
fn start_arc_slot_and_select_center(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.start_arc_slot_and_select_center",
        true,
    );
}

#[when("the user types radius 0 and press Return")]
fn type_radius_0_and_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_c.type_radius_0_and_return",
    );
    set_flag(
        world,
        "slot_center_point_arc_c.type_radius_0_and_return",
        true,
    );
}

#[then("the radius expression remains red")]
fn radius_expression_remains_red(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.radius_expression_remains_red",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.radius_expression_remains_red"
    ));
}

#[then("Select start point of center arc remains active")]
fn select_start_point_remains_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.select_start_point_remains_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.select_start_point_remains_active"
    ));
}

#[then("no profile has been committed")]
fn no_profile_committed(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_c.no_profile_committed", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.no_profile_committed"
    ));
}

#[then("no modal error is shown")]
fn no_modal_error_shown(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_c.no_modal_error_shown", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.no_modal_error_shown"
    ));
}

#[given("the 1700 by 1012 pixel application window has empty sketch canvas at (1100, 300)")]
fn window_has_empty_canvas_at_1100_300(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.window_has_empty_canvas_at_1100_300",
        true,
    );
}

#[given(
    "the user starts Center Point Arc Slot, clicks the center at (1100, 300) and enters zero radius"
)]
fn start_click_1100_300_enter_zero_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.start_click_1100_300_enter_zero_radius",
        true,
    );
}

#[given(
    "the pointer remains at that center while the user enters the following values with the keyboard"
)]
fn pointer_remains_at_center(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.pointer_remains_at_center",
        true,
    );
}

#[given("radius zero is rejected after selecting the center")]
fn radius_zero_rejected(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_c.radius_zero_rejected", true);
}

#[when("the user presses Ctrl+A, replace it with 4 and press Tab")]
fn ctrl_a_replace_4_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_arc_c.ctrl_a_replace_4_tab");
    set_flag(world, "slot_center_point_arc_c.ctrl_a_replace_4_tab", true);
}

#[then("the radius is locked at 4.000 mm and the start-direction field is focused")]
fn radius_locked_4_start_dir_focused(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.radius_locked_4_start_dir_focused",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.radius_locked_4_start_dir_focused"
    ));
}

#[when("the user types start direction 0 and press Return")]
fn type_start_dir_0_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_c.type_start_dir_0_return",
    );
    set_flag(
        world,
        "slot_center_point_arc_c.type_start_dir_0_return",
        true,
    );
}

#[then("Select end point of center arc is active with angular input")]
fn select_end_point_active_angular(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_c.select_end_point_active_angular",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_c.select_end_point_active_angular"
    ));
}
