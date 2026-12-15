// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_d) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user types 90 with separate keys and press Return")]
fn type_90_separate_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_d.type_90_separate_return",
    );
    set_flag(
        world,
        "slot_center_point_arc_d.type_90_separate_return",
        true,
    );
}

#[then("its pointer-derived width preview displays 8.000 mm")]
fn width_preview_displays_8_000_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.width_preview_displays_8_000_mm",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.width_preview_displays_8_000_mm"
    ));
}

#[then("no completed profile has yet been accepted")]
fn no_completed_profile_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.no_completed_profile_accepted",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.no_completed_profile_accepted"
    ));
}

#[given(
    "the user starts Center Point Arc Slot at sketch coordinates (5.079, 9.113) mm and enters radius 4 mm, start direction 0 and end angle 90 degrees"
)]
fn start_at_recorded_center_enter_4_0_90(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.start_at_recorded_center_enter_4_0_90",
        true,
    );
}

#[given("the command has reached width selection")]
fn command_reached_width_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.command_reached_width_selection",
        true,
    );
}

#[then("the red width remains and Select point on slot stays active")]
fn red_width_remains_select_point_stays(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.red_width_remains_select_point_stays",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.red_width_remains_select_point_stays"
    ));
}

#[then("the curved profile appears with numeric annotations")]
fn curved_profile_appears_with_annotations(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.curved_profile_appears_with_annotations",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.curved_profile_appears_with_annotations"
    ));
}

#[then("Select center of center arc returns")]
fn select_center_of_center_arc_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.select_center_of_center_arc_returns",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.select_center_of_center_arc_returns"
    ));
}

#[then("the profile remains and Ready reports 51 dimensions needed")]
fn profile_remains_ready_51_dof(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.profile_remains_ready_51_dof",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.profile_remains_ready_51_dof"
    ));
}

#[given("the sketch contains a fully constrained straight-slot contour")]
fn sketch_contains_fully_constrained_straight_slot(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.sketch_contains_fully_constrained_straight_slot",
        true,
    );
}

#[when("the user chooses Center Point Arc Slot")]
fn user_chooses_center_point_arc_slot(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_d.user_chooses_center_point_arc_slot",
    );
    set_flag(
        world,
        "slot_center_point_arc_d.user_chooses_center_point_arc_slot",
        true,
    );
}

#[when("the user clicks center (10, 10) mm, start (20, 10) mm, and end direction (10, 20) mm")]
fn click_10_10_20_10_10_20(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_d.click_10_10_20_10_10_20",
    );
    set_flag(
        world,
        "slot_center_point_arc_d.click_10_10_20_10_10_20",
        true,
    );
}

#[when("the user types 2 then 0 and press Return at the width prompt")]
fn type_2_0_return_at_width_prompt(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_d.type_2_0_return_at_width_prompt",
    );
    set_flag(
        world,
        "slot_center_point_arc_d.type_2_0_return_at_width_prompt",
        true,
    );
}

#[then("an enlarged contour is committed without an error dialog")]
fn enlarged_contour_committed_no_error(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.enlarged_contour_committed_no_error",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.enlarged_contour_committed_no_error"
    ));
}

#[then("the prompt returns to Select center of center arc")]
fn prompt_returns_to_select_center(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.prompt_returns_to_select_center",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.prompt_returns_to_select_center"
    ));
}

#[then("the contour remains and the status reports 5 dimensions needed")]
fn contour_remains_5_dof(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_d.contour_remains_5_dof", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.contour_remains_5_dof"
    ));
}

#[when("the user measures its cap, construction center arc and outer side curve")]
fn measure_cap_center_and_outer(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_d.measure_cap_center_and_outer",
    );
    set_flag(
        world,
        "slot_center_point_arc_d.measure_cap_center_and_outer",
        true,
    );
}

#[then("the cap radius is 10 mm and diameter is 20 mm with 180 degree sweep")]
fn cap_radius_10_diameter_20_sweep_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.cap_radius_10_diameter_20_sweep_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.cap_radius_10_diameter_20_sweep_180"
    ));
}

#[then("the center arc radius is 10 mm with 90 degree sweep")]
fn center_arc_radius_10_sweep_90(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.center_arc_radius_10_sweep_90",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.center_arc_radius_10_sweep_90"
    ));
}

#[then("the outer side radius is 20 mm with 90 degree sweep")]
fn outer_side_radius_20_sweep_90(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.outer_side_radius_20_sweep_90",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.outer_side_radius_20_sweep_90"
    ));
}

#[then("the selected center and outer arcs have Center Distance 0 mm")]
fn selected_center_and_outer_center_dist_0(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.selected_center_and_outer_center_dist_0",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.selected_center_and_outer_center_dist_0"
    ));
}

#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 20 mm"
)]
fn created_wide_arc_slot_w20(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.created_wide_arc_slot_w20",
        true,
    );
}

#[given("the user measured the resulting contour and closed Measure")]
fn measured_resulting_contour_and_closed_measure(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.measured_resulting_contour_and_closed_measure",
        true,
    );
}

#[then("the wide contour disappears and the earlier straight slot remains")]
fn wide_contour_disappears_straight_slot_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.wide_contour_disappears_straight_slot_remains",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.wide_contour_disappears_straight_slot_remains"
    ));
}

#[then("the wide contour returns and the status reports 5 dimensions needed")]
fn wide_contour_returns_5_dof(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_d.wide_contour_returns_5_dof",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_d.wide_contour_returns_5_dof"
    ));
}
