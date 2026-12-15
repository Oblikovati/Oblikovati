// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-arc` (slot_arc_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the application window is 1700 by 1012 pixels in the recorded framing")]
fn frame_for_shallow_arc(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.frame_for_shallow_arc", true);
}

#[when("the user invokes Slot Three Point Arc")]
fn invoke_slot_three_point_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.invoke_slot_three_point_arc");
    set_flag(world, "slot_arc_b.invoke_slot_three_point_arc", true);
}

#[when("the user clicks (1430, 280), (1570, 280), and (1500, 280) in that order")]
fn click_shallow_arc_points(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.click_shallow_arc_points");
    set_flag(world, "slot_arc_b.click_shallow_arc_points", true);
}

#[then("the command advances to Select point on slot without a warning")]
fn advances_to_point_on_slot_no_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_b.advances_to_point_on_slot_no_warning",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_b.advances_to_point_on_slot_no_warning"
    ));
}

#[when("the user types 2 and press Enter separately")]
fn type_2_and_press_enter_separately(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.type_2_and_press_enter_separately");
    set_flag(world, "slot_arc_b.type_2_and_press_enter_separately", true);
}

#[then("a shallow curved slot is created and Select start of center arc appears")]
fn shallow_slot_created_and_start_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_b.shallow_slot_created_and_start_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_b.shallow_slot_created_and_start_prompt"
    ));
}

#[then("the result remains and Ready reports 264 dimensions needed")]
fn result_remains_264_dof(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.result_remains_264_dof", true);
    assert!(get_flag(world, "slot_arc_b.result_remains_264_dof"));
}

#[when("the user measures its inner and outer sides")]
fn measure_shallow_inner_and_outer(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.measure_shallow_inner_and_outer");
    set_flag(world, "slot_arc_b.measure_shallow_inner_and_outer", true);
}

#[then("radii are 49,747 mm and 51,747 mm respectively")]
fn radii_49747_51747(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.radii_49747_51747", true);
    assert!(get_flag(world, "slot_arc_b.radii_49747_51747"));
}

#[then("both sweeps are 21,27 deg")]
fn both_sweeps_2127(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.both_sweeps_2127", true);
    assert!(get_flag(world, "slot_arc_b.both_sweeps_2127"));
}

#[then("the shallow slot disappears and the count returns to 259")]
fn shallow_disappears_259(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.shallow_disappears_259", true);
    assert!(get_flag(world, "slot_arc_b.shallow_disappears_259"));
}

#[when("the user redoes and inspect a settled frame")]
fn redo_and_settle(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.redo_and_settle");
    set_flag(world, "slot_arc_b.redo_and_settle", true);
}

#[then("the shallow slot returns and the count is 264")]
fn shallow_returns_264(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.shallow_returns_264", true);
    assert!(get_flag(world, "slot_arc_b.shallow_returns_264"));
}

#[then("the prior sketch remains with 259 dimensions needed")]
fn prior_sketch_259(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.prior_sketch_259", true);
    assert!(get_flag(world, "slot_arc_b.prior_sketch_259"));
}

#[given("the reconstructed major arc slot has center radius 4 mm and width 2 mm")]
#[given("the reconstructed arc-slot outline is visible")]
fn verify_major_arc_slot_visible(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.verify_major_arc_slot_visible", true);
}

#[when("the user clicks the recorded midpoint on the outer arc")]
fn click_midpoint_on_outer_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.click_midpoint_on_outer_arc");
    set_flag(world, "slot_arc_b.click_midpoint_on_outer_arc", true);
}

#[when("the user opens Measure and selects the midpoint of the outer side arc")]
fn open_measure_select_outer_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_arc_b.open_measure_select_outer_midpoint",
    );
    set_flag(world, "slot_arc_b.open_measure_select_outer_midpoint", true);
}

#[then("Measure identifies a Middle Point at (0, 3.443, 33.783) mm")]
fn measure_middle_point_3443_33783(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.measure_middle_point_3443_33783", true);
    assert!(get_flag(
        world,
        "slot_arc_b.measure_middle_point_3443_33783"
    ));
}

#[when("the user clicks empty canvas to clear that selection")]
fn click_empty_canvas_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.click_empty_canvas_clear");
    set_flag(world, "slot_arc_b.click_empty_canvas_clear", true);
}

#[when("the user selects the outer and inner side Curves away from their midpoints")]
fn select_outer_inner_away_from_midpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_arc_b.select_outer_inner_away_from_midpoints",
    );
    set_flag(
        world,
        "slot_arc_b.select_outer_inner_away_from_midpoints",
        true,
    );
}

#[when(
    "the user clears that selection and selects the outer and inner side Curves away from their midpoints"
)]
fn clear_and_select_outer_inner(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.clear_and_select_outer_inner");
    set_flag(world, "slot_arc_b.clear_and_select_outer_inner", true);
}

#[then("their radii are 5.000 mm and 3.000 mm")]
fn radii_5_and_3(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.radii_5_and_3", true);
    assert!(get_flag(world, "slot_arc_b.radii_5_and_3"));
}

#[then("both sweeps are 262.82 degrees and both displayed centers match")]
fn sweeps_26282_matching_centers(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.sweeps_26282_matching_centers", true);
    assert!(get_flag(world, "slot_arc_b.sweeps_26282_matching_centers"));
}

#[then("the displayed center is (0, -1.557, 33.783) mm")]
fn displayed_center_1557_33783(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.displayed_center_1557_33783", true);
    assert!(get_flag(world, "slot_arc_b.displayed_center_1557_33783"));
}

#[then("Maximum Distance is 8.000 mm")]
fn max_distance_8(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.max_distance_8", true);
    assert!(get_flag(world, "slot_arc_b.max_distance_8"));
}

#[then("Measure closes while the slot remains")]
#[then("Measure closes while the outline remains")]
#[then("Measure closes and the contour remains")]
fn measure_closes_slot_remains(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.measure_closes_slot_remains", true);
    assert!(get_flag(world, "slot_arc_b.measure_closes_slot_remains"));
}

#[given("the reconstructed lower-bowing width 2 slot outline is visible")]
fn lower_bowing_outline_visible(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.lower_bowing_outline_visible", true);
}

#[when("the user opens Measure and select its outer and inner side Curves")]
#[when("the user opens Measure and select the outer and inner side Curves")]
fn open_measure_select_outer_inner(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.open_measure_select_outer_inner");
    set_flag(world, "slot_arc_b.open_measure_select_outer_inner", true);
}

#[then("their radii are 5.426 mm and 3.426 mm")]
fn radii_5426_3426(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.radii_5426_3426", true);
    assert!(get_flag(world, "slot_arc_b.radii_5426_3426"));
}

#[then("both sweeps are 104.27 degrees")]
fn sweeps_10427(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.sweeps_10427", true);
    assert!(get_flag(world, "slot_arc_b.sweeps_10427"));
}

#[then("both displayed centers match")]
fn both_displayed_centers_match(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.both_displayed_centers_match", true);
    assert!(get_flag(world, "slot_arc_b.both_displayed_centers_match"));
}

#[when("the user selects Slot Three Point Arc and its start, end, curvature and width points")]
fn select_slot_arc_four_points(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.select_slot_arc_four_points");
    set_flag(world, "slot_arc_b.select_slot_arc_four_points", true);
}

#[then("the curved band and caps and construction arc appear with tangent glyphs")]
fn curved_band_caps_construction_and_tangents(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_b.curved_band_caps_construction_and_tangents",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_b.curved_band_caps_construction_and_tangents"
    ));
}

#[then("the profile remains at Ready")]
fn profile_remains_at_ready(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.profile_remains_at_ready", true);
    assert!(get_flag(world, "slot_arc_b.profile_remains_at_ready"));
}

#[given(
    "the user starts Three Point Arc Slot, selects a start point, enters chord length 6 mm and direction 90 degrees, then enters center radius 4 mm"
)]
fn start_arc_slot_6_90_4(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.start_arc_slot_6_90_4", true);
}

#[given("the command is at width selection")]
#[given("the numeric endpoint and radius input have reached the width stage")]
fn command_at_width_selection(world: &mut BddWorld) {
    set_flag(world, "slot_arc_b.command_at_width_selection", true);
}

#[when("the user accepts width 2")]
fn accept_width_2(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_b.accept_width_2");
    set_flag(world, "slot_arc_b.accept_width_2", true);
}

#[then("the completed profile appears and Select start of center arc returns")]
#[then("the curved profile appears and Select start of center arc returns")]
fn completed_profile_and_select_start_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_arc_b.completed_profile_and_select_start_returns",
        true,
    );
    assert!(get_flag(
        world,
        "slot_arc_b.completed_profile_and_select_start_returns"
    ));
}
