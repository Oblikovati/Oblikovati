// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_a) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::{annotation, round_tool},
        measure_tool,
        primitives_group::rect_tool,
    },
    slot_tool, slot_variants,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_0_90_2(world: &mut BddWorld) {
    slot_variants::draw_center_point_arc_slot_r4_90(world, "2");
    slot_tool::leave(world);
}

#[when("the user opens Measure and select the two side Curves")]
fn open_measure_select_outer_inner(world: &mut BddWorld) {
    slot_variants::measure_arc_slot_sides(world);
}

#[then("both sweeps are 90.00 degrees with matching displayed centers")]
fn both_sweeps_90_matching_centers(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Angle 90.00 deg"]);
}

#[then("both displayed centers are (0, 5.079, 9.113) mm")]
#[then("both displayed centers are (0,5.079,9.113) mm")]
fn both_centers_0_5_079_9_113(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Center Point (0.000, 5.079, 9.113) mm"]);
}

#[then("Maximum Distance is 5.831 mm")]
fn max_dist_5_831(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 5.831 mm"]);
}

#[when("the user opens the slot width dimension and types 3")]
fn open_width_dim_type_3(world: &mut BddWorld) {
    rect_tool::open_editor(world, "2");
    round_tool::type_keys(world, "3");
}

#[when("the user presses Escape and reopens the width dimension")]
fn press_escape_reopen_width_dim(world: &mut BddWorld) {
    annotation::escape(world, 1);
    rect_tool::reopen(world);
}

#[then("Edit Dimension shows retained 2 mm")]
fn edit_dimension_shows_retained_2_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "2 mm");
}

#[given("its width dimension is open with retained 2 mm")]
fn width_dim_open_retained_2(world: &mut BddWorld) {
    rect_tool::open_editor(world, "2");
    expect::field_value(world, "Value", "2 mm");
}

#[then("the curved band and caps visibly widen")]
fn curved_band_and_caps_widen(world: &mut BddWorld) {
    slot_variants::arc_slot_is_wide(world, 3.0);
}

#[then("Ready reports 51 dimensions needed")]
fn ready_reports_51_dof(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 51);
}

#[then("width 3 and radius 4 and sweep 90 annotations remain")]
fn width_3_radius_4_sweep_90_remain(world: &mut BddWorld) {
    annotation::shown(world, &["3", "4", "90.00"]);
    slot_variants::arc_slot_is_wide(world, 3.0);
}

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, then changed its width to 3 mm"
)]
fn created_recorded_then_width_3(world: &mut BddWorld) {
    slot_variants::draw_center_point_arc_slot_r4_90(world, "2");
    slot_tool::leave(world);
    rect_tool::change(world, "2", "3");
    slot_variants::arc_slot_is_wide(world, 3.0);
}

#[given("the earlier displayed common center was (0, 5.079, 9.113) mm and sweep was 90.00 degrees")]
fn earlier_center_and_sweep_recorded(world: &mut BddWorld) {
    slot_variants::arc_slot_drawn(world);
}

#[then("Center Distance is 0.000 mm and Minimum Distance is 3.000 mm")]
fn min_dist_3_center_dist_0(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 0.000 mm", "Minimum Distance 3.000 mm"],
    );
}

#[then("both retain the earlier displayed common center and sweep 90.00 degrees")]
fn retain_common_center_and_sweep_90(world: &mut BddWorld) {
    slot_tool::both_caps_report(
        world,
        &["Center Point (0.000, 5.079, 9.113) mm", "Angle 90.00 deg"],
    );
}

#[then("Maximum Distance is 6.042 mm")]
fn max_dist_6_042(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 6.042 mm"]);
}

#[given(
    "the user creates a Center Point Arc Slot using radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn create_empty_yz_arc_slot_4_0_90_2(world: &mut BddWorld) {
    slot_variants::draw_center_point_arc_slot_r4_90(world, "2");
}

#[given(
    "the user exits the command, edits the width dimension to 3 mm and accepts it in this session"
)]
fn exit_and_edit_width_3(world: &mut BddWorld) {
    slot_tool::leave(world);
    rect_tool::change(world, "2", "3");
    slot_variants::arc_slot_is_wide(world, 3.0);
}

#[when("the user opens its sweep dimension")]
fn open_sweep_dimension(world: &mut BddWorld) {
    rect_tool::open_editor(world, "90.00");
}

#[when("type 1, 2, and 0 separately and press Enter")]
fn type_1_2_0_separately_enter(world: &mut BddWorld) {
    annotation::type_value(world, "120");
}

#[then("the editor closes and the annotation reads 120.00")]
fn editor_closes_annotation_120(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["120.00"]);
}

#[then("the curved band extends")]
fn curved_band_extends(world: &mut BddWorld) {
    slot_variants::sides_turn_by(world, 120.0);
}

#[then("the status is Ready with 51 dimensions needed")]
fn status_ready_51_dof(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 51);
}
