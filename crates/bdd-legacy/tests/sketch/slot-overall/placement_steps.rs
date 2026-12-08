// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for scenarios 01, 05, 06, 07, 08, 09, 11, 12, and 14 of `slot-overall`.
use super::super::ApplicationWorld;
use super::slot_overall_helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint};
use oblikovati_viewport::ViewportPhysicalKey;

// slot-overall-11 & 12
#[given(
    "the user starts Overall Slot, selects a start point and enters length 10 mm and angle 0 degrees"
)]
fn start_overall_10_0(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.expect_status("Select end point");
    h::type_digits_separately(world, "10");
    h::press_tab(world);
    h::type_digits_separately(world, "0");
    h::press_enter(world);
    world.expect_status("Select point on slot");
}

#[when("the user enters width 20 and press Return")]
fn enter_width_20_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "20");
    h::press_enter(world);
}

#[then("Create Slot by Overall Length reports the corner points were coincident")]
fn reports_corner_points_coincident(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Slot by Overall Length");
    assert!(
        text.contains("corner points were coincident")
            || text.contains("cornerpoints were coincident")
            || text.to_lowercase().contains("coincident"),
        "expected failure dialog 'Create Slot by Overall Length' mentioning coincident corner points, got {text:?}"
    );
}

#[then("no slot profile is retained")]
fn no_slot_profile_retained(world: &mut ApplicationWorld) {
    h::assert_no_slot_present(world);
}

#[when("the user clicks Cancel in the failure window")]
fn click_cancel_in_failure_window(world: &mut ApplicationWorld) {
    world.click_text("Cancel");
    world.pump(Vec::new());
}

#[then("the failure closes and the command requests a new start point")]
fn failure_closes_requests_start_point(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_placement_failure.is_none(),
        "expected failure window to close"
    );
    world.expect_status("Select start point");
}

#[given(
    "the user starts Overall Slot, selects a start point, enters length 10 mm, angle 0 degrees and width 20 mm"
)]
fn start_overall_10_0_width_20(world: &mut ApplicationWorld) {
    start_overall_10_0(world);
    enter_width_20_and_return(world);
    reports_corner_points_coincident(world);
}

#[given("the user cancels the resulting failure dialog and Select start point is active")]
fn cancel_failure_dialog_start_active(world: &mut ApplicationWorld) {
    click_cancel_in_failure_window(world);
    failure_closes_requests_start_point(world);
}

#[when("the user selects a new start point")]
fn select_new_start_point(world: &mut ApplicationWorld) {
    world.sketch_click(h::START_POINT);
    world.expect_status("Select end point");
}

#[when("the user enters length 10 and angle 0 using separate key presses")]
fn enter_length_10_angle_0_separately(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "10");
    h::press_tab(world);
    h::type_digits_separately(world, "0");
    h::press_enter(world);
    world.expect_status("Select point on slot");
}

#[when("the user enters width 4 and press Return")]
fn enter_width_4_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
}

#[then("a rounded slot and construction centerline appear with annotations 10 and 4")]
fn slot_and_centerline_with_10_and_4(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_annotation("10");
    world.expect_annotation("4");
}

#[then("the command requests a new start point")]
#[then("the command returns to Select start point")]
#[then("the prompt returns to Select start point")]
fn command_requests_start_point(world: &mut ApplicationWorld) {
    world.expect_status("Select start point");
}

#[then("the slot remains and Ready returns")]
fn slot_remains_and_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_slot_present(world);
}

// slot-overall-01
#[when("the user selects Overall Slot and supply two endpoints and a width point")]
fn select_and_place_pointer_overall_slot(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.sketch_click(h::END_POINT);
    world.sketch_click(h::WIDTH_POINT);
    world.hover(h::CLEAR_POINTER);
}

#[then("a rounded slot outline and construction centerline appear with constraint glyphs")]
fn verify_overall_slot_and_glyphs(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    let geom = world.edited_geometry();
    let tangents = geom
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
        .count();
    let parallels = geom
        .constraints()
        .iter()
        .filter(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Lines {
                    relation: LineRelation::Parallel,
                    ..
                }
            )
        })
        .count();
    assert_eq!(tangents, 4, "expected 4 tangent constraints");
    assert_eq!(parallels, 1, "expected 1 parallel constraint");
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    let texts: Vec<&str> = world.frame.runs.iter().map(|r| r.text.as_str()).collect();
    assert!(
        texts.iter().filter(|t| **t == "T").count() >= 4,
        "expected visible tangent T glyphs in {texts:?}"
    );
}

// slot-overall-05 & 14
#[given(
    "the user starts Overall Slot, selects a start point and enters length 6 mm and direction 90 degrees"
)]
fn start_overall_6_90(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.expect_status("Select end point");
    h::type_digits_separately(world, "6");
    h::press_tab(world);
    h::type_digits_separately(world, "90");
    h::press_enter(world);
    world.expect_status("Select point on slot");
}

#[when("the user accepts the recovered width 3")]
fn accept_recovered_width_3(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
    world.expect_hud_value_invalid("0");
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("the accepted profile remains with annotations 6, 3 and 90.00")]
#[then("the profile remains with annotations 6, 3 and 90.00")]
fn profile_remains_with_6_3_90(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_slot_present(world);
    world.expect_annotation("6");
    world.expect_annotation("3");
    world.expect_annotation("90.00");
}

// slot-overall-06
#[given("the sketch is Ready")]
fn given_sketch_is_ready(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    world.expect_ready();
}

#[when("the user starts Overall Slot and select a start point")]
fn when_start_overall_and_select_start(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.hover(h::END_POINT);
}

#[then("the prompt changes to Select end point with length and angle fields")]
fn prompt_end_point_with_two_fields(world: &mut ApplicationWorld) {
    world.expect_status("Select end point");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD fields at end-point stage");
    assert_eq!(hud.fields.len(), 2, "expected length and angle HUD fields");
}

#[then("Ready returns without a retained slot or construction centerline")]
#[then("the partial profile is discarded and Ready returns")]
fn discarded_and_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    h::assert_no_slot_present(world);
}

// slot-overall-07 & 08
#[given("the user starts Overall Slot and selects a start point")]
fn given_start_overall_and_select_start(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.expect_status("Select end point");
}

#[when("the user selects a distinct end point")]
#[when("the user chooses a distinct end point")]
fn select_distinct_end_point(world: &mut ApplicationWorld) {
    world.sketch_click(h::END_POINT);
    world.hover(h::WIDTH_POINT);
}

#[when("the user clicks the same requested screen position as the end point")]
fn click_same_start_as_end(world: &mut ApplicationWorld) {
    world.sketch_click(h::START_POINT);
}

#[then("Select end point remains with zero length and no error dialog")]
fn end_point_remains_zero_length(world: &mut ApplicationWorld) {
    world.expect_status("Select end point");
    assert!(
        world.state().sketch_placement_failure.is_none(),
        "expected no error dialog on repeated start point"
    );
}

#[when("the user presses 4 and Enter in the point-on-slot field separately")]
fn press_4_and_enter_separately(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "4");
    h::press_enter(world);
}

#[then("the slot and construction centerline are committed with annotation 4")]
fn slot_committed_with_annotation_4(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_annotation("4");
}

// slot-overall-09
#[given(
    "the user starts Overall Slot, selects a start point, repeats the same point as its end, then selects a distinct end and enters width 4 mm in this session"
)]
fn create_oblique_after_repeated_start(world: &mut ApplicationWorld) {
    h::sync_baseline(world);
    h::start_overall_slot(world);
    world.sketch_click(h::START_POINT);
    world.sketch_click(h::START_POINT);
    world.sketch_click(h::END_POINT);
    world.hover(h::WIDTH_POINT);
    h::type_digits_separately(world, "4");
    h::press_enter(world);
    world.expect_status("Select start point");
}

#[then("the new slot and annotation disappear")]
fn new_slot_and_annotation_disappear(world: &mut ApplicationWorld) {
    h::assert_no_slot_present(world);
}

#[then("the slot, construction centerline, and annotation return")]
fn slot_centerline_annotation_return(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_annotation("4");
}

// slot-overall-14
#[given("the slot preview is horizontal in the recorded Right view")]
fn slot_preview_horizontal_right_view(world: &mut ApplicationWorld) {
    world.hover(h::WIDTH_POINT);
    world.expect_status("Select point on slot");
}

#[when("the user enters width 0 and press Return")]
fn enter_width_0_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "0");
    h::press_enter(world);
}

#[then("the expression remains red and Select point on slot remains active")]
fn zero_width_expression_red_active(world: &mut ApplicationWorld) {
    world.expect_hud_value_invalid("0");
    world.expect_status("Select point on slot");
}

#[then("no completed slot or failure dialog appears")]
fn no_slot_or_failure_dialog(world: &mut ApplicationWorld) {
    h::assert_no_slot_present(world);
    assert!(
        world.state().sketch_placement_failure.is_none(),
        "expected no failure dialog on zero width"
    );
}

#[when("the user presses Ctrl+A, enter 3 and press Return")]
fn ctrl_a_enter_3_return(world: &mut ApplicationWorld) {
    h::press_ctrl_a(world);
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("the rounded profile and centerline appear and Select start point returns")]
fn rounded_profile_and_start_point_returns(world: &mut ApplicationWorld) {
    h::assert_slot_present(world);
    world.expect_status("Select start point");
}
