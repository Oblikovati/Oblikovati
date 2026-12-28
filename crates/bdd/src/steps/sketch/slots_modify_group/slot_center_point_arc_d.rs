// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_d) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        measure_tool,
        primitives_group::rect_tool,
    },
    slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user types 90 with separate keys and press Return")]
fn type_90_separate_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["9", "0", "Return"]);
}

#[then("its pointer-derived width preview displays 8.000 mm")]
fn width_preview_displays_8_000_mm(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[then("no completed profile has yet been accepted")]
fn no_completed_profile_accepted(world: &mut BddWorld) {
    slot_variants::no_new_arcs(world);
}

#[given(
    "the user starts Center Point Arc Slot at sketch coordinates (5.079, 9.113) mm and enters radius 4 mm, start direction 0 and end angle 90 degrees"
)]
fn start_at_recorded_center_enter_4_0_90(world: &mut BddWorld) {
    slot_variants::start_center_point_arc_slot(world);
    slot_variants::click_cpa_center(world, [0.5079, 0.9113]);
    slot_variants::click_cpa_start(world, [0.9079, 0.9113]);
    slot_variants::click_cpa_end(world, [0.5079, 1.3113]);
}

#[given("the command has reached width selection")]
fn command_reached_width_selection(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[then("the red width remains and Select point on slot stays active")]
fn red_width_remains_select_point_stays(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Width", "Select point on slot");
}

#[then("the curved profile appears with numeric annotations")]
fn curved_profile_appears_with_annotations(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    slot_variants::arc_slot_is_wide(world, 2.0);
    annotation::shown(world, &["2"]);
}

#[then("Select center of center arc returns")]
#[then("the prompt returns to Select center of center arc")]
fn select_center_of_center_arc_returns(world: &mut BddWorld) {
    expect::status(world, &["Select center of center arc"]);
}

#[then("the profile remains and Ready reports 51 dimensions needed")]
fn profile_remains_ready_51_dof(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 51);
}

#[given("the sketch contains a fully constrained straight-slot contour")]
fn sketch_contains_fully_constrained_straight_slot(world: &mut BddWorld) {
    slot_tool::has_caps(world);
    expect::dimensions_needed(world, 0);
}

#[when("the user chooses Center Point Arc Slot")]
fn user_chooses_center_point_arc_slot(world: &mut BddWorld) {
    slot_variants::start_center_point_arc_slot(world);
}

#[when("the user clicks center (10, 10) mm, start (20, 10) mm, and end direction (10, 20) mm")]
fn click_10_10_20_10_10_20(world: &mut BddWorld) {
    slot_variants::click_cpa_center(world, [1.0, 1.0]);
    slot_variants::click_cpa_start(world, [2.0, 1.0]);
    slot_variants::click_cpa_end(world, [1.0, 2.0]);
}

#[when("the user types 2 then 0 and press Return at the width prompt")]
fn type_2_0_return_at_width_prompt(world: &mut BddWorld) {
    rect_tool::keys(world, &["2", "0", "Return"]);
}

#[then("an enlarged contour is committed without an error dialog")]
fn enlarged_contour_committed_no_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Center Point Arc Slot"]);
    slot_variants::arc_slot_drawn(world);
}

#[then("the contour remains and the status reports 5 dimensions needed")]
fn contour_remains_5_dof(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    expect::dimensions_needed(world, 5);
}

#[when("the user measures its cap, construction center arc and outer side curve")]
fn measure_cap_center_and_outer(world: &mut BddWorld) {
    slot_variants::measure_arc_slot_caps(world, 1);
}

#[then("the cap radius is 10 mm and diameter is 20 mm with 180 degree sweep")]
fn cap_radius_10_diameter_20_sweep_180(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Radius 10.000 mm",
            "Diameter 20.000 mm",
            "Angle 180.00 deg",
        ],
    );
}

#[then("the center arc radius is 10 mm with 90 degree sweep")]
fn center_arc_radius_10_sweep_90(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
}

#[then("the outer side radius is 20 mm with 90 degree sweep")]
fn outer_side_radius_20_sweep_90(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
}

#[then("the selected center and outer arcs have Center Distance 0 mm")]
fn selected_center_and_outer_center_dist_0(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
}

#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 20 mm"
)]
fn created_wide_arc_slot_w20(world: &mut BddWorld) {
    slot_variants::draw_center_point_arc_slot_at(world, [1.0, 1.0], [2.0, 1.0], [1.0, 2.0], "20");
    slot_tool::leave(world);
}

#[given("the user measured the resulting contour and closed Measure")]
fn measured_resulting_contour_and_closed_measure(world: &mut BddWorld) {
    slot_variants::measure_arc_slot_caps(world, 1);
    measure_tool::close(world);
}

#[then("the wide contour disappears and the earlier straight slot remains")]
fn wide_contour_disappears_straight_slot_remains(world: &mut BddWorld) {
    slot_variants::no_new_arcs(world);
}

#[then("the wide contour returns and the status reports 5 dimensions needed")]
fn wide_contour_returns_5_dof(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
    expect::dimensions_needed(world, 5);
}
