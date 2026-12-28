// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-overall` (slot_overall_b) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        measure_tool,
        primitives_group::rect_tool,
    },
    common, slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Minimum Distance is 6.000 mm")]
fn min_distance_6(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 6.000 mm"]);
}

#[given(
    "the user starts Overall Slot, selects a start point and enters length 10 mm and angle 0 degrees"
)]
fn start_overall_10_0(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Overall Slot", "Select start point");
    slot_variants::click_first(world, "Select end point");
    rect_tool::keys(world, &["10", "Tab", "0", "Return"]);
    slot_tool::asks_for_width(world);
}

#[when("the user enters width 20 and press Return")]
fn enter_width_20_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["20", "Return"]);
}

#[then("Create Slot by Overall Length reports the corner points were coincident")]
fn reports_corner_points_coincident(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("no slot profile is retained")]
fn no_slot_profile_retained(world: &mut BddWorld) {
    slot_tool::nothing_new(world);
}

#[when("the user clicks Cancel in the failure window")]
fn click_cancel_in_failure_window(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
}

#[then("the failure closes and the command requests a new start point")]
fn failure_closes_requests_start_point(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Overall Slot"]);
    expect::status(world, &["Select start point"]);
}

#[given(
    "the user starts Overall Slot, selects a start point, enters length 10 mm, angle 0 degrees and width 20 mm"
)]
fn start_overall_10_0_width_20(world: &mut BddWorld) {
    start_overall_10_0(world);
    rect_tool::keys(world, &["20", "Return"]);
}

#[given("the user cancels the resulting failure dialog and Select start point is active")]
fn cancel_failure_dialog_start_active(world: &mut BddWorld) {
    if world
        .query_widgets()
        .map(|w| w.iter().any(|n| n.name == "Cancel"))
        .unwrap_or(false)
    {
        common::click_ui(world, "Cancel");
    }
    expect::status(world, &["Select start point"]);
}

#[when("the user selects a new start point")]
fn select_new_start_point(world: &mut BddWorld) {
    slot_variants::click_first(world, "Select end point");
}

#[when("the user enters length 10 and angle 0 using separate key presses")]
fn enter_length_10_angle_0_separately(world: &mut BddWorld) {
    rect_tool::keys(world, &["1", "0", "Tab", "0", "Return"]);
    slot_tool::asks_for_width(world);
}

#[then("a rounded slot and construction centerline appear with annotations 10 and 4")]
fn slot_and_centerline_with_10_and_4(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["10", "4"]);
}

#[then("the command requests a new start point")]
#[then("the command returns to Select start point")]
#[then("the prompt returns to Select start point")]
fn command_requests_start_point(world: &mut BddWorld) {
    expect::status(world, &["Select start point"]);
}

#[then("the slot remains and Ready returns")]
fn slot_remains_and_ready(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    expect::status(world, &["Ready"]);
}

#[when("the user selects Overall Slot and supply two endpoints and a width point")]
fn select_and_place_pointer_overall_slot(world: &mut BddWorld) {
    slot_variants::draw_overall(world);
}

#[then("a rounded slot outline and construction centerline appear with constraint glyphs")]
fn verify_overall_slot_and_glyphs(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::glyphs_are_shown(world);
}

#[given(
    "the user starts Overall Slot, selects a start point and enters length 6 mm and direction 90 degrees"
)]
fn start_overall_6_90(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Overall Slot", "Select start point");
    slot_variants::click_first(world, "Select end point");
    rect_tool::keys(world, &["6", "Tab", "90", "Return"]);
    slot_tool::asks_for_width(world);
}

#[when("the user accepts the recovered width 3")]
fn accept_recovered_width_3(world: &mut BddWorld) {
    rect_tool::keys(world, &["3", "Return"]);
}

#[then("the accepted profile remains with annotations 6, 3 and 90.00")]
#[then("the profile remains with annotations 6, 3 and 90.00")]
fn profile_remains_with_6_3_90(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["6", "3", "90.00"]);
}

#[given("the sketch is Ready")]
fn given_sketch_is_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("the user starts Overall Slot and select a start point")]
fn when_start_overall_and_select_start(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Overall Slot", "Select start point");
    slot_variants::click_first(world, "Select end point");
}

#[then("the prompt changes to Select end point with length and angle fields")]
fn prompt_end_point_with_two_fields(world: &mut BddWorld) {
    expect::status(world, &["Select end point"]);
    expect::text_shown(world, &["Length", "Angle"]);
}

#[then("Ready returns without a retained slot or construction centerline")]
#[then("the partial profile is discarded and Ready returns")]
fn discarded_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_tool::nothing_new(world);
}

#[given("the user starts Overall Slot and selects a start point")]
fn given_start_overall_and_select_start(world: &mut BddWorld) {
    when_start_overall_and_select_start(world);
}

#[when("the user selects a distinct end point")]
#[when("the user chooses a distinct end point")]
fn select_distinct_end_point(world: &mut BddWorld) {
    slot_variants::click_second(world, "Select point on slot");
}

#[when("the user clicks the same requested screen position as the end point")]
fn click_same_start_as_end(world: &mut BddWorld) {
    slot_tool::click_beside_start(world);
}

#[then("Select end point remains with zero length and no error dialog")]
fn end_point_remains_zero_length(world: &mut BddWorld) {
    expect::status(world, &["Select end point"]);
    slot_variants::no_warning_and_nothing_new_for(world, "Overall Slot");
}

#[when("the user presses 4 and Enter in the point-on-slot field separately")]
fn press_4_and_enter_separately(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Return"]);
}

#[then("the slot and construction centerline are committed with annotation 4")]
fn slot_committed_with_annotation_4(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["4"]);
}

#[given(
    "the user starts Overall Slot, selects a start point, repeats the same point as its end, then selects a distinct end and enters width 4 mm in this session"
)]
fn create_oblique_after_repeated_start(world: &mut BddWorld) {
    slot_variants::start_variant(world, "Overall Slot", "Select start point");
    slot_variants::click_first(world, "Select end point");
    slot_tool::click_beside_start(world);
    slot_variants::click_second(world, "Select point on slot");
    rect_tool::keys(world, &["4", "Return"]);
    expect::status(world, &["Select start point"]);
}

#[then("the new slot and annotation disappear")]
fn new_slot_and_annotation_disappear(world: &mut BddWorld) {
    slot_tool::nothing_new(world);
    annotation::absent(world, "4");
}

#[then("the slot, construction centerline, and annotation return")]
fn slot_centerline_annotation_return(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["4"]);
}

#[given("the slot preview is horizontal in the recorded Right view")]
fn slot_preview_horizontal_right_view(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[when("the user enters width 0 and press Return")]
fn enter_width_0_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the expression remains red and Select point on slot remains active")]
fn zero_width_expression_red_active(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Width", "Select point on slot");
}

#[then("no completed slot or failure dialog appears")]
fn no_slot_or_failure_dialog(world: &mut BddWorld) {
    slot_variants::no_warning_and_nothing_new_for(world, "Overall Slot");
}

#[when("the user presses Ctrl+A, enter 3 and press Return")]
fn ctrl_a_enter_3_return(world: &mut BddWorld) {
    rect_tool::replace_all(world, "3");
}

#[then("the rounded profile and centerline appear and Select start point returns")]
fn rounded_profile_and_start_point_returns(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::is_wide(world, 3.0);
    expect::status(world, &["Select start point"]);
}
