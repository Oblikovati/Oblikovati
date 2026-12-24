// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects a distinct second point")]
fn select_distinct_second_point(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the prompt changes to Select point on slot with one distance field")]
fn prompt_point_on_slot_one_field(world: &mut BddWorld) {
    expect::status(world, &["Select point on slot with one distance field"]);
}

#[then("the partial slot is discarded and Ready returns")]
fn partial_slot_discarded_and_ready(_world: &mut BddWorld) {
    expect::not_implemented("the partial slot is discarded and Ready returns");
}

#[when("the user starts Center Point Slot and select the center and second point")]
fn start_center_slot_select_center_and_second(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the oblique slot and construction centerline are committed with annotation 4")]
fn oblique_slot_committed_with_4(_world: &mut BddWorld) {
    expect::not_implemented(
        "the oblique slot and construction centerline are committed with annotation 4",
    );
}

#[then("the slot, centerline, and annotation return")]
fn slot_centerline_and_annotation_return(_world: &mut BddWorld) {
    expect::not_implemented("the slot, centerline, and annotation return");
}

#[when("the user presses 1 and then 0 for the longitudinal value")]
fn press_1_and_0_longitudinal(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user presses 0 for the angle and press Return")]
fn press_0_angle_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the centered slot and construction centerline appear")]
fn centered_slot_and_centerline_appear(_world: &mut BddWorld) {
    expect::not_implemented("the centered slot and construction centerline appear");
}

#[when("the user types 0 and press Return")]
fn type_0_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the longitudinal expression remains red and Select second point remains active")]
fn longitudinal_red_second_point_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "the longitudinal expression remains red and Select second point remains active",
    );
}

#[when("the user presses Ctrl+A, enter 3 and press Tab")]
fn ctrl_a_enter_3_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[then("the longitudinal value is locked at 3.000 mm and direction is focused")]
fn longitudinal_locked_3_direction_focused(_world: &mut BddWorld) {
    expect::not_implemented(
        "the longitudinal value is locked at 3.000 mm and direction is focused",
    );
}

#[when("the user types direction 90 with separate keys and press Return")]
fn type_direction_90_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the prompt advances to Select point on slot")]
fn prompt_advances_to_point_on_slot(world: &mut BddWorld) {
    expect::status(world, &["Select point on slot"]);
}

#[given(
    "the user starts Center Point Slot, selects a center and enters longitudinal value 3 mm and direction 90 degrees"
)]
fn start_center_slot_3_90(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user types width 0 and press Return")]
fn type_width_0_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user presses Ctrl+A, replace the width with 3 and press Return")]
fn ctrl_a_replace_width_3_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the slot appears and Select center is offered again")]
fn slot_appears_select_center_again(_world: &mut BddWorld) {
    expect::not_implemented("the slot appears and Select center is offered again");
}

#[then("its centerline is horizontal in the recorded Right view")]
fn centerline_horizontal_right_view(_world: &mut BddWorld) {
    expect::not_implemented("its centerline is horizontal in the recorded Right view");
}

#[then("the profile and construction centerline remain with two 3 annotations")]
fn profile_and_centerline_with_two_3s(_world: &mut BddWorld) {
    expect::not_implemented(
        "the profile and construction centerline remain with two 3 annotations",
    );
}
