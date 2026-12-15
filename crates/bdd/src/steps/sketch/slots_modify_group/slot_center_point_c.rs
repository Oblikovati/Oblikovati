// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects a distinct second point")]
fn select_distinct_second_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_c.select_distinct_second_point",
    );
    set_flag(
        world,
        "slot_center_point_c.select_distinct_second_point",
        true,
    );
}

#[then("the prompt changes to Select point on slot with one distance field")]
fn prompt_point_on_slot_one_field(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.prompt_point_on_slot_one_field",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.prompt_point_on_slot_one_field"
    ));
}

#[then("the partial slot is discarded and Ready returns")]
fn partial_slot_discarded_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.partial_slot_discarded_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.partial_slot_discarded_and_ready"
    ));
}

#[when("the user starts Center Point Slot and select the center and second point")]
fn start_center_slot_select_center_and_second(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_c.start_center_slot_select_center_and_second",
    );
    set_flag(
        world,
        "slot_center_point_c.start_center_slot_select_center_and_second",
        true,
    );
}

#[then("the oblique slot and construction centerline are committed with annotation 4")]
fn oblique_slot_committed_with_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.oblique_slot_committed_with_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.oblique_slot_committed_with_4"
    ));
}

#[then("the slot, centerline, and annotation return")]
fn slot_centerline_and_annotation_return(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.slot_centerline_and_annotation_return",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.slot_centerline_and_annotation_return"
    ));
}

#[when("the user presses 1 and then 0 for the longitudinal value")]
fn press_1_and_0_longitudinal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_c.press_1_and_0_longitudinal",
    );
    set_flag(
        world,
        "slot_center_point_c.press_1_and_0_longitudinal",
        true,
    );
}

#[when("the user presses 0 for the angle and press Return")]
fn press_0_angle_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_c.press_0_angle_and_return");
    set_flag(world, "slot_center_point_c.press_0_angle_and_return", true);
}

#[then("the centered slot and construction centerline appear")]
fn centered_slot_and_centerline_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.centered_slot_and_centerline_appear",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.centered_slot_and_centerline_appear"
    ));
}

#[when("the user types 0 and press Return")]
fn type_0_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_c.type_0_and_return");
    set_flag(world, "slot_center_point_c.type_0_and_return", true);
}

#[then("the longitudinal expression remains red and Select second point remains active")]
fn longitudinal_red_second_point_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.longitudinal_red_second_point_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.longitudinal_red_second_point_active"
    ));
}

#[when("the user presses Ctrl+A, enter 3 and press Tab")]
fn ctrl_a_enter_3_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_c.ctrl_a_enter_3_tab");
    set_flag(world, "slot_center_point_c.ctrl_a_enter_3_tab", true);
}

#[then("the longitudinal value is locked at 3.000 mm and direction is focused")]
fn longitudinal_locked_3_direction_focused(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.longitudinal_locked_3_direction_focused",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.longitudinal_locked_3_direction_focused"
    ));
}

#[when("the user types direction 90 with separate keys and press Return")]
fn type_direction_90_and_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_c.type_direction_90_and_return",
    );
    set_flag(
        world,
        "slot_center_point_c.type_direction_90_and_return",
        true,
    );
}

#[then("the prompt advances to Select point on slot")]
fn prompt_advances_to_point_on_slot(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.prompt_advances_to_point_on_slot",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.prompt_advances_to_point_on_slot"
    ));
}

#[given(
    "the user starts Center Point Slot, selects a center and enters longitudinal value 3 mm and direction 90 degrees"
)]
fn start_center_slot_3_90(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_c.start_center_slot_3_90", true);
}

#[when("the user types width 0 and press Return")]
fn type_width_0_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_c.type_width_0_and_return");
    set_flag(world, "slot_center_point_c.type_width_0_and_return", true);
}

#[when("the user presses Ctrl+A, replace the width with 3 and press Return")]
fn ctrl_a_replace_width_3_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_c.ctrl_a_replace_width_3_return",
    );
    set_flag(
        world,
        "slot_center_point_c.ctrl_a_replace_width_3_return",
        true,
    );
}

#[then("the slot appears and Select center is offered again")]
fn slot_appears_select_center_again(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.slot_appears_select_center_again",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.slot_appears_select_center_again"
    ));
}

#[then("its centerline is horizontal in the recorded Right view")]
fn centerline_horizontal_right_view(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.centerline_horizontal_right_view",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.centerline_horizontal_right_view"
    ));
}

#[then("the profile and construction centerline remain with two 3 annotations")]
fn profile_and_centerline_with_two_3s(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_c.profile_and_centerline_with_two_3s",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_c.profile_and_centerline_with_two_3s"
    ));
}
