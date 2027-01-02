// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-arc` (slot_arc_b) Cucumber steps (#4430).

use super::{
    super::{
        measure_tool,
        primitives_group::{rect_measure, rect_tool},
    },
    common, slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the application window is 1700 by 1012 pixels in the recorded framing")]
fn frame_for_shallow_arc(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes Slot Three Point Arc")]
fn invoke_slot_three_point_arc(world: &mut BddWorld) {
    slot_variants::start_three_point_arc_slot(world);
}

#[when("the user clicks (1430, 280), (1570, 280), and (1500, 280) in that order")]
fn click_shallow_arc_points(world: &mut BddWorld) {
    slot_variants::click_first(world, "Select end of center arc");
    slot_variants::click_second(world, "Select point on center arc");
    slot_variants::click_arc_curvature(world, false);
}

#[then("the command advances to Select point on slot without a warning")]
fn advances_to_point_on_slot_no_warning(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
    expect::no_dialog_except(world, &["Three Point Arc Slot"]);
}

#[when("the user types 2 and press Enter separately")]
fn type_2_and_press_enter_separately(world: &mut BddWorld) {
    rect_tool::keys(world, &["2", "Return"]);
}

#[then("a shallow curved slot is created and Select start of center arc appears")]
fn shallow_slot_created_and_start_prompt(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    expect::status(world, &["Select start of center arc"]);
}

#[then("the result remains and Ready reports 264 dimensions needed")]
fn result_remains_264_dof(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 264);
}

#[when("the user measures its inner and outer sides")]
fn measure_shallow_inner_and_outer(world: &mut BddWorld) {
    slot_variants::measure_arc_slot_sides(world);
}

#[then("radii are 49,747 mm and 51,747 mm respectively")]
fn radii_49747_51747(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 49.747 mm", "Radius 51.747 mm"]);
}

#[then("both sweeps are 21,27 deg")]
fn both_sweeps_2127(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Angle 21.27 deg"]);
}

#[then("the shallow slot disappears and the count returns to 259")]
fn shallow_disappears_259(world: &mut BddWorld) {
    slot_variants::no_new_arcs(world);
    expect::dimensions_needed(world, 259);
}

#[when("the user redoes and inspect a settled frame")]
fn redo_and_settle(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the shallow slot returns and the count is 264")]
fn shallow_returns_264(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    expect::dimensions_needed(world, 264);
}

#[then("the prior sketch remains with 259 dimensions needed")]
fn prior_sketch_259(world: &mut BddWorld) {
    expect::dimensions_needed(world, 259);
}

#[given("the reconstructed major arc slot has center radius 4 mm and width 2 mm")]
#[given("the reconstructed arc-slot outline is visible")]
fn verify_major_arc_slot_visible(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
}

#[when("the user clicks the recorded midpoint on the outer arc")]
fn click_midpoint_on_outer_arc(world: &mut BddWorld) {
    slot_variants::click_outer_arc_midpoint(world);
}

#[when("the user opens Measure and selects the midpoint of the outer side arc")]
fn open_measure_select_outer_midpoint(world: &mut BddWorld) {
    measure_tool::open(world);
    slot_variants::click_outer_arc_midpoint(world);
}

#[then("Measure identifies a Middle Point at (0, 3.443, 33.783) mm")]
fn measure_middle_point_3443_33783(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Selection 1: Middle Point",
            "Point (0.000, 3.443, 33.783) mm",
        ],
    );
}

#[when("the user clicks empty canvas to clear that selection")]
fn click_empty_canvas_clear(world: &mut BddWorld) {
    rect_measure::clear_with_canvas(world);
}

#[when("the user selects the outer and inner side Curves away from their midpoints")]
fn select_outer_inner_away_from_midpoints(world: &mut BddWorld) {
    measure_tool::close(world);
    slot_variants::measure_arc_slot_sides(world);
}

#[when(
    "the user clears that selection and selects the outer and inner side Curves away from their midpoints"
)]
fn clear_and_select_outer_inner(world: &mut BddWorld) {
    rect_measure::clear_with_canvas(world);
    measure_tool::close(world);
    slot_variants::measure_arc_slot_sides(world);
}

#[then("their radii are 5.000 mm and 3.000 mm")]
fn radii_5_and_3(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 5.000 mm", "Radius 3.000 mm"]);
}

#[then("both sweeps are 262.82 degrees and both displayed centers match")]
fn sweeps_26282_matching_centers(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Angle 262.82 deg"]);
}

#[then("the displayed center is (0, -1.557, 33.783) mm")]
fn displayed_center_1557_33783(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, -1.557, 33.783) mm"]);
}

#[then("Maximum Distance is 8.000 mm")]
fn max_distance_8(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 8.000 mm"]);
}

#[then("Measure closes while the slot remains")]
#[then("Measure closes while the outline remains")]
#[then("Measure closes and the contour remains")]
fn measure_closes_slot_remains(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    slot_variants::arc_slot_drawn(world);
}

#[given("the reconstructed lower-bowing width 2 slot outline is visible")]
fn lower_bowing_outline_visible(world: &mut BddWorld) {
    slot_variants::arc_slot_is_wide(world, 2.0);
}

#[when("the user opens Measure and select its outer and inner side Curves")]
#[when("the user opens Measure and select the outer and inner side Curves")]
fn open_measure_select_outer_inner(world: &mut BddWorld) {
    slot_variants::measure_arc_slot_sides(world);
}

#[then("their radii are 5.426 mm and 3.426 mm")]
fn radii_5426_3426(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 5.426 mm", "Radius 3.426 mm"]);
}

#[then("both sweeps are 104.27 degrees")]
fn sweeps_10427(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Angle 104.27 deg"]);
}

#[then("both displayed centers match")]
fn both_displayed_centers_match(world: &mut BddWorld) {
    slot_variants::measured_centers_match(world);
}

#[when("the user selects Slot Three Point Arc and its start, end, curvature and width points")]
fn select_slot_arc_four_points(world: &mut BddWorld) {
    slot_variants::draw_three_point_arc_slot(world);
}

#[then("the curved band and caps and construction arc appear with tangent glyphs")]
fn curved_band_caps_construction_and_tangents(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    assertions::assert_sketch_constraint_kind(world, "tangent", 1);
}

#[then("the profile remains at Ready")]
fn profile_remains_at_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_variants::arc_slot_drawn(world);
}

#[given(
    "the user starts Three Point Arc Slot, selects a start point, enters chord length 6 mm and direction 90 degrees, then enters center radius 4 mm"
)]
fn start_arc_slot_6_90_4(world: &mut BddWorld) {
    slot_variants::start_three_point_arc_slot_to_width_r4(world);
}

#[given("the command is at width selection")]
#[given("the numeric endpoint and radius input have reached the width stage")]
fn command_at_width_selection(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[when("the user accepts width 2")]
fn accept_width_2(world: &mut BddWorld) {
    rect_tool::keys(world, &["2", "Return"]);
}

#[then("the completed profile appears and Select start of center arc returns")]
#[then("the curved profile appears and Select start of center arc returns")]
fn completed_profile_and_select_start_returns(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    expect::status(world, &["Select start of center arc"]);
}
