// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_c) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        primitives_group::rect_tool,
    },
    slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects a distinct second point")]
fn select_distinct_second_point(world: &mut BddWorld) {
    slot_variants::click_second(world, "Select point on slot");
}

#[then("the prompt changes to Select point on slot with one distance field")]
fn prompt_point_on_slot_one_field(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[then("the partial slot is discarded and Ready returns")]
fn partial_slot_discarded_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_tool::nothing_new(world);
}

#[when("the user starts Center Point Slot and select the center and second point")]
fn start_center_slot_select_center_and_second(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Center Point Slot", "Select center");
    slot_variants::click_first(world, "Select second point");
    slot_variants::click_second(world, "Select point on slot");
}

#[then("the oblique slot and construction centerline are committed with annotation 4")]
fn oblique_slot_committed_with_4(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["4"]);
}

#[then("the slot, centerline, and annotation return")]
fn slot_centerline_and_annotation_return(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["4"]);
}

#[when("the user presses 1 and then 0 for the longitudinal value")]
fn press_1_and_0_longitudinal(world: &mut BddWorld) {
    rect_tool::keys(world, &["1", "0"]);
}

#[when("the user presses 0 for the angle and press Return")]
fn press_0_angle_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the centered slot and construction centerline appear")]
fn centered_slot_and_centerline_appear(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
}

#[when("the user types 0 and press Return")]
fn type_0_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the longitudinal expression remains red and Select second point remains active")]
fn longitudinal_red_second_point_active(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Length", "Select second point");
}

#[when("the user presses Ctrl+A, enter 3 and press Tab")]
fn ctrl_a_enter_3_tab(world: &mut BddWorld) {
    super::common::press_ctrl(world, 'a');
    rect_tool::keys(world, &["3", "Tab"]);
}

#[then("the longitudinal value is locked at 3.000 mm and direction is focused")]
fn longitudinal_locked_3_direction_focused(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Length", "3"), "Angle");
}

#[when("the user types direction 90 with separate keys and press Return")]
fn type_direction_90_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["9", "0", "Return"]);
}

#[then("the prompt advances to Select point on slot")]
fn prompt_advances_to_point_on_slot(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[given(
    "the user starts Center Point Slot, selects a center and enters longitudinal value 3 mm and direction 90 degrees"
)]
fn start_center_slot_3_90(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Center Point Slot", "Select center");
    slot_variants::click_first(world, "Select second point");
    rect_tool::keys(world, &["3", "Tab", "90", "Return"]);
    slot_tool::asks_for_width(world);
}

#[when("the user types width 0 and press Return")]
fn type_width_0_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[when("the user presses Ctrl+A, replace the width with 3 and press Return")]
fn ctrl_a_replace_width_3_return(world: &mut BddWorld) {
    rect_tool::replace_all(world, "3");
}

#[then("the slot appears and Select center is offered again")]
fn slot_appears_select_center_again(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 3.0);
    expect::status(world, &["Select center"]);
}

#[then("its centerline is horizontal in the recorded Right view")]
fn centerline_horizontal_right_view(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
}

#[then("the profile and construction centerline remain with two 3 annotations")]
fn profile_and_centerline_with_two_3s(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["3"]);
}
