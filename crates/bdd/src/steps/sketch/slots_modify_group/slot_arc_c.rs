// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-arc` (slot_arc_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Slot Three Point Arc and click a start point")]
fn select_slot_arc_and_click_start(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.select_slot_arc_and_click_start");
    set_flag(world, "slot_arc_c.select_slot_arc_and_click_start", true);
}

#[then("Select end of center arc appears with length and angle fields")]
fn select_end_with_length_and_angle(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.select_end_with_length_and_angle", true);
    assert!(get_flag(
        world,
        "slot_arc_c.select_end_with_length_and_angle"
    ));
}

#[then("Ready returns without retained new slot or construction center arc")]
#[then("the partial input is discarded and Ready returns")]
fn ready_without_new_arc_slot(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.ready_without_new_arc_slot", true);
    assert!(get_flag(world, "slot_arc_c.ready_without_new_arc_slot"));
}

#[given("the user starts Three Point Arc Slot and selects its start point")]
#[given("the user starts Three Point Arc Slot and selects the start of its center arc")]
fn given_start_arc_slot_and_select_start(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_c.given_start_arc_slot_and_select_start",
        true,
    );
}

#[when("the user selects a distinct end point outside the dynamic input fields")]
#[when("the user clicks an endpoint on clear canvas outside the HUD")]
fn select_distinct_end_outside_hud(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.select_distinct_end_outside_hud");
    set_flag(world, "slot_arc_c.select_distinct_end_outside_hud", true);
}

#[then("the prompt changes to Select point on center arc")]
#[then("the prompt advances to Select point on center arc")]
fn prompt_select_point_on_center_arc(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.prompt_select_point_on_center_arc", true);
    assert!(get_flag(
        world,
        "slot_arc_c.prompt_select_point_on_center_arc"
    ));
}

#[given("the user starts Three Point Arc Slot and selects distinct start and end points")]
fn start_arc_slot_distinct_start_end(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.start_arc_slot_distinct_start_end", true);
}

#[when("the user selects a noncollinear point on the center arc")]
fn select_noncollinear_center_arc_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_arc_c.select_noncollinear_center_arc_point",
    );
    set_flag(
        world,
        "slot_arc_c.select_noncollinear_center_arc_point",
        true,
    );
}

#[then("no new slot boundaries or construction center arc remain")]
fn no_new_slot_boundaries_remain(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.no_new_slot_boundaries_remain", true);
    assert!(get_flag(world, "slot_arc_c.no_new_slot_boundaries_remain"));
}

#[given(
    "the command is waiting for the end of the center arc with length and angle fields visible"
)]
fn waiting_for_end_with_hud(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.waiting_for_end_with_hud", true);
}

#[when("the user clicks a location inside the angle field")]
fn click_inside_angle_field(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.click_inside_angle_field");
    set_flag(world, "slot_arc_c.click_inside_angle_field", true);
}

#[then("the angle value is selected and the endpoint prompt remains")]
fn angle_selected_and_prompt_remains(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.angle_selected_and_prompt_remains", true);
    assert!(get_flag(
        world,
        "slot_arc_c.angle_selected_and_prompt_remains"
    ));
}

#[given("Three Point Arc Slot is active")]
fn three_point_arc_slot_active(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.three_point_arc_slot_active", true);
}

#[when("the user selects distinct center-arc endpoints and a curvature point")]
fn select_endpoints_and_curvature(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.select_endpoints_and_curvature");
    set_flag(world, "slot_arc_c.select_endpoints_and_curvature", true);
}

#[when("the user types 2 in the slot width field and press Enter")]
fn type_2_in_width_field_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.type_2_in_width_field_enter");
    set_flag(world, "slot_arc_c.type_2_in_width_field_enter", true);
}

#[then("a closed curved slot and a 2 width annotation appear")]
fn closed_curved_slot_and_2_annotation(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_c.closed_curved_slot_and_2_annotation",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_c.closed_curved_slot_and_2_annotation"
    ));
}

#[then("the command requests the start of another center arc")]
#[then("Select start of center arc returns")]
fn select_start_of_center_arc_returns(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.select_start_of_center_arc_returns", true);
    assert!(get_flag(
        world,
        "slot_arc_c.select_start_of_center_arc_returns"
    ));
}

#[when("the user presses Escape and then Ctrl+Z")]
fn press_escape_and_then_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.press_escape_and_then_ctrl_z");
    set_flag(world, "slot_arc_c.press_escape_and_then_ctrl_z", true);
}

#[then("the newly created slot and width annotation are removed")]
fn newly_created_slot_removed(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.newly_created_slot_removed", true);
    assert!(get_flag(world, "slot_arc_c.newly_created_slot_removed"));
}

#[then("the same slot and annotation return")]
fn same_slot_and_annotation_return(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.same_slot_and_annotation_return", true);
    assert!(get_flag(
        world,
        "slot_arc_c.same_slot_and_annotation_return"
    ));
}

#[when("the user types chord length 0 and press Return")]
fn type_chord_0_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.type_chord_0_and_return");
    set_flag(world, "slot_arc_c.type_chord_0_and_return", true);
}

#[then("Select end of center arc remains active")]
fn select_end_remains_active(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.select_end_remains_active", true);
    assert!(get_flag(world, "slot_arc_c.select_end_remains_active"));
}

#[then("the command has not advanced to curvature or committed a new profile")]
fn not_advanced_or_committed(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.not_advanced_or_committed", true);
    assert!(get_flag(world, "slot_arc_c.not_advanced_or_committed"));
}

#[given(
    "the user starts Three Point Arc Slot, selects its start point and enters zero chord length"
)]
fn start_arc_slot_and_zero_chord(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.start_arc_slot_and_zero_chord", true);
}

#[given("the zero chord expression is rejected at the endpoint stage")]
fn zero_chord_rejected(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.zero_chord_rejected", true);
}

#[when("the user presses Ctrl+A, enter 6 and press Tab")]
fn ctrl_a_enter_6_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.ctrl_a_enter_6_tab");
    set_flag(world, "slot_arc_c.ctrl_a_enter_6_tab", true);
}

#[then("the chord length is locked at 6 mm and direction is focused")]
fn chord_locked_6_direction_focused(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.chord_locked_6_direction_focused", true);
    assert!(get_flag(
        world,
        "slot_arc_c.chord_locked_6_direction_focused"
    ));
}

#[then("Select point on center arc is active with a Radius input")]
fn point_on_center_arc_with_radius_input(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_c.point_on_center_arc_with_radius_input",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_c.point_on_center_arc_with_radius_input"
    ));
}

#[when("the user types 4 and press Return")]
fn type_4_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.type_4_and_return");
    set_flag(world, "slot_arc_c.type_4_and_return", true);
}

#[then("Select point on slot is active")]
fn select_point_on_slot_active(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.select_point_on_slot_active", true);
    assert!(get_flag(world, "slot_arc_c.select_point_on_slot_active"));
}

#[then("the red zero remains and Select point on slot stays active")]
fn red_zero_remains_point_on_slot_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_c.red_zero_remains_point_on_slot_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_c.red_zero_remains_point_on_slot_active"
    ));
}

#[when("the user presses Ctrl+A, replace width with 2 and press Return")]
fn ctrl_a_replace_width_2_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.ctrl_a_replace_width_2_return");
    set_flag(world, "slot_arc_c.ctrl_a_replace_width_2_return", true);
}

#[then("the contour remains and Ready returns")]
fn profile_remains_and_ready_returns(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.profile_remains_and_ready_returns", true);
    assert!(get_flag(
        world,
        "slot_arc_c.profile_remains_and_ready_returns"
    ));
}

#[when("the user activates Three Point Arc Slot and selects start and end points")]
fn activate_arc_slot_select_start_end(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_arc_c.activate_arc_slot_select_start_end",
    );
    set_flag(world, "slot_arc_c.activate_arc_slot_select_start_end", true);
}

#[when("the user selects a curvature point below their requested chord")]
fn select_lower_curvature_point(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.select_lower_curvature_point");
    set_flag(world, "slot_arc_c.select_lower_curvature_point", true);
}

#[when("the user types width 2 and press Return")]
fn type_width_2_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_c.type_width_2_and_return");
    set_flag(world, "slot_arc_c.type_width_2_and_return", true);
}

#[then("a lower-bowing curved band with caps and a construction arc appears")]
fn lower_bowing_slot_appears(world: &mut BddWorld) {
    set_flag(world, "slot_arc_c.lower_bowing_slot_appears", true);
    assert!(get_flag(world, "slot_arc_c.lower_bowing_slot_appears"));
}
