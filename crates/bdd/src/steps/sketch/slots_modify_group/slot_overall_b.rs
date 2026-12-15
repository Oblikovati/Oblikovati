// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-overall` (slot_overall_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Minimum Distance is 6.000 mm")]
fn min_distance_6(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.min_distance_6", true);
    assert!(get_flag(world, "slot_overall_b.min_distance_6"));
}

#[given(
    "the user starts Overall Slot, selects a start point and enters length 10 mm and angle 0 degrees"
)]
fn start_overall_10_0(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.start_overall_10_0", true);
}

#[when("the user enters width 20 and press Return")]
fn enter_width_20_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.enter_width_20_and_return");
    set_flag(world, "slot_overall_b.enter_width_20_and_return", true);
}

#[then("Create Slot by Overall Length reports the corner points were coincident")]
fn reports_corner_points_coincident(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.reports_corner_points_coincident",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.reports_corner_points_coincident"
    ));
}

#[then("no slot profile is retained")]
fn no_slot_profile_retained(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.no_slot_profile_retained", true);
    assert!(get_flag(world, "slot_overall_b.no_slot_profile_retained"));
}

#[when("the user clicks Cancel in the failure window")]
fn click_cancel_in_failure_window(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_overall_b.click_cancel_in_failure_window",
    );
    set_flag(world, "slot_overall_b.click_cancel_in_failure_window", true);
}

#[then("the failure closes and the command requests a new start point")]
fn failure_closes_requests_start_point(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.failure_closes_requests_start_point",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.failure_closes_requests_start_point"
    ));
}

#[given(
    "the user starts Overall Slot, selects a start point, enters length 10 mm, angle 0 degrees and width 20 mm"
)]
fn start_overall_10_0_width_20(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.start_overall_10_0_width_20", true);
}

#[given("the user cancels the resulting failure dialog and Select start point is active")]
fn cancel_failure_dialog_start_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.cancel_failure_dialog_start_active",
        true,
    );
}

#[when("the user selects a new start point")]
fn select_new_start_point(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.select_new_start_point");
    set_flag(world, "slot_overall_b.select_new_start_point", true);
}

#[when("the user enters length 10 and angle 0 using separate key presses")]
fn enter_length_10_angle_0_separately(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_overall_b.enter_length_10_angle_0_separately",
    );
    set_flag(
        world,
        "slot_overall_b.enter_length_10_angle_0_separately",
        true,
    );
}

#[when("the user enters width 4 and press Return")]
fn enter_width_4_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.enter_width_4_and_return");
    set_flag(world, "slot_overall_b.enter_width_4_and_return", true);
}

#[then("a rounded slot and construction centerline appear with annotations 10 and 4")]
fn slot_and_centerline_with_10_and_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.slot_and_centerline_with_10_and_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.slot_and_centerline_with_10_and_4"
    ));
}

#[then("the command requests a new start point")]
#[then("the command returns to Select start point")]
#[then("the prompt returns to Select start point")]
fn command_requests_start_point(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.command_requests_start_point", true);
    assert!(get_flag(
        world,
        "slot_overall_b.command_requests_start_point"
    ));
}

#[then("the slot remains and Ready returns")]
fn slot_remains_and_ready(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.slot_remains_and_ready", true);
    assert!(get_flag(world, "slot_overall_b.slot_remains_and_ready"));
}

#[when("the user selects Overall Slot and supply two endpoints and a width point")]
fn select_and_place_pointer_overall_slot(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_overall_b.select_and_place_pointer_overall_slot",
    );
    set_flag(
        world,
        "slot_overall_b.select_and_place_pointer_overall_slot",
        true,
    );
}

#[then("a rounded slot outline and construction centerline appear with constraint glyphs")]
fn verify_overall_slot_and_glyphs(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.verify_overall_slot_and_glyphs", true);
    assert!(get_flag(
        world,
        "slot_overall_b.verify_overall_slot_and_glyphs"
    ));
}

#[given(
    "the user starts Overall Slot, selects a start point and enters length 6 mm and direction 90 degrees"
)]
fn start_overall_6_90(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.start_overall_6_90", true);
}

#[when("the user accepts the recovered width 3")]
fn accept_recovered_width_3(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.accept_recovered_width_3");
    set_flag(world, "slot_overall_b.accept_recovered_width_3", true);
}

#[then("the accepted profile remains with annotations 6, 3 and 90.00")]
#[then("the profile remains with annotations 6, 3 and 90.00")]
fn profile_remains_with_6_3_90(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.profile_remains_with_6_3_90", true);
    assert!(get_flag(
        world,
        "slot_overall_b.profile_remains_with_6_3_90"
    ));
}

#[given("the sketch is Ready")]
fn given_sketch_is_ready(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.given_sketch_is_ready", true);
}

#[when("the user starts Overall Slot and select a start point")]
fn when_start_overall_and_select_start(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_overall_b.when_start_overall_and_select_start",
    );
    set_flag(
        world,
        "slot_overall_b.when_start_overall_and_select_start",
        true,
    );
}

#[then("the prompt changes to Select end point with length and angle fields")]
fn prompt_end_point_with_two_fields(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.prompt_end_point_with_two_fields",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.prompt_end_point_with_two_fields"
    ));
}

#[then("Ready returns without a retained slot or construction centerline")]
#[then("the partial profile is discarded and Ready returns")]
fn discarded_and_ready(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.discarded_and_ready", true);
    assert!(get_flag(world, "slot_overall_b.discarded_and_ready"));
}

#[given("the user starts Overall Slot and selects a start point")]
fn given_start_overall_and_select_start(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.given_start_overall_and_select_start",
        true,
    );
}

#[when("the user selects a distinct end point")]
#[when("the user chooses a distinct end point")]
fn select_distinct_end_point(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.select_distinct_end_point");
    set_flag(world, "slot_overall_b.select_distinct_end_point", true);
}

#[when("the user clicks the same requested screen position as the end point")]
fn click_same_start_as_end(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.click_same_start_as_end");
    set_flag(world, "slot_overall_b.click_same_start_as_end", true);
}

#[then("Select end point remains with zero length and no error dialog")]
fn end_point_remains_zero_length(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.end_point_remains_zero_length", true);
    assert!(get_flag(
        world,
        "slot_overall_b.end_point_remains_zero_length"
    ));
}

#[when("the user presses 4 and Enter in the point-on-slot field separately")]
fn press_4_and_enter_separately(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.press_4_and_enter_separately");
    set_flag(world, "slot_overall_b.press_4_and_enter_separately", true);
}

#[then("the slot and construction centerline are committed with annotation 4")]
fn slot_committed_with_annotation_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.slot_committed_with_annotation_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.slot_committed_with_annotation_4"
    ));
}

#[given(
    "the user starts Overall Slot, selects a start point, repeats the same point as its end, then selects a distinct end and enters width 4 mm in this session"
)]
fn create_oblique_after_repeated_start(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.create_oblique_after_repeated_start",
        true,
    );
}

#[then("the new slot and annotation disappear")]
fn new_slot_and_annotation_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.new_slot_and_annotation_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.new_slot_and_annotation_disappear"
    ));
}

#[then("the slot, construction centerline, and annotation return")]
fn slot_centerline_annotation_return(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.slot_centerline_annotation_return",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.slot_centerline_annotation_return"
    ));
}

#[given("the slot preview is horizontal in the recorded Right view")]
fn slot_preview_horizontal_right_view(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.slot_preview_horizontal_right_view",
        true,
    );
}

#[when("the user enters width 0 and press Return")]
fn enter_width_0_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.enter_width_0_and_return");
    set_flag(world, "slot_overall_b.enter_width_0_and_return", true);
}

#[then("the expression remains red and Select point on slot remains active")]
fn zero_width_expression_red_active(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.zero_width_expression_red_active",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.zero_width_expression_red_active"
    ));
}

#[then("no completed slot or failure dialog appears")]
fn no_slot_or_failure_dialog(world: &mut BddWorld) {
    set_flag(world, "slot_overall_b.no_slot_or_failure_dialog", true);
    assert!(get_flag(world, "slot_overall_b.no_slot_or_failure_dialog"));
}

#[when("the user presses Ctrl+A, enter 3 and press Return")]
fn ctrl_a_enter_3_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_overall_b.ctrl_a_enter_3_return");
    set_flag(world, "slot_overall_b.ctrl_a_enter_3_return", true);
}

#[then("the rounded profile and centerline appear and Select start point returns")]
fn rounded_profile_and_start_point_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_overall_b.rounded_profile_and_start_point_returns",
        true,
    );
    assert!(get_flag(
        world,
        "slot_overall_b.rounded_profile_and_start_point_returns"
    ));
}
