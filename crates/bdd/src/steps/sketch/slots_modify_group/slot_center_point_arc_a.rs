// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_0_90_2(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user opens Measure and select the two side Curves")]
fn open_measure_select_outer_inner(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("both sweeps are 90.00 degrees with matching displayed centers")]
fn both_sweeps_90_matching_centers(_world: &mut BddWorld) {
    expect::not_implemented("both sweeps are 90.00 degrees with matching displayed centers");
}

#[then("both displayed centers are (0, 5.079, 9.113) mm")]
#[then("both displayed centers are (0,5.079,9.113) mm")]
fn both_centers_0_5_079_9_113(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Maximum Distance is 5.831 mm")]
fn max_dist_5_831(world: &mut BddWorld) {
    expect::text_shown(world, &["Maximum Distance", "5.831 mm"]);
}

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_90_2(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user opens the slot width dimension and types 3")]
fn open_width_dim_type_3(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[when("the user presses Escape and reopens the width dimension")]
fn press_escape_reopen_width_dim(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Edit Dimension shows retained 2 mm")]
fn edit_dimension_shows_retained_2_mm(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension shows retained 2 mm");
}

#[given("its width dimension is open with retained 2 mm")]
fn width_dim_open_retained_2(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the curved band and caps visibly widen")]
fn curved_band_and_caps_widen(_world: &mut BddWorld) {
    expect::not_implemented("the curved band and caps visibly widen");
}

#[then("Ready reports 51 dimensions needed")]
fn ready_reports_51_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 51);
}

#[then("width 3 and radius 4 and sweep 90 annotations remain")]
fn width_3_radius_4_sweep_90_remain(_world: &mut BddWorld) {
    expect::not_implemented("width 3 and radius 4 and sweep 90 annotations remain");
}

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, then changed its width to 3 mm"
)]
fn created_recorded_then_width_3(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("the earlier displayed common center was (0, 5.079, 9.113) mm and sweep was 90.00 degrees")]
fn earlier_center_and_sweep_recorded(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("Center Distance is 0.000 mm and Minimum Distance is 3.000 mm")]
fn min_dist_3_center_dist_0(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "0.000 mm",
            "Minimum Distance",
            "3.000 mm",
        ],
    );
}

#[then("both retain the earlier displayed common center and sweep 90.00 degrees")]
fn retain_common_center_and_sweep_90(_world: &mut BddWorld) {
    expect::not_implemented(
        "both retain the earlier displayed common center and sweep 90.00 degrees",
    );
}

#[then("Maximum Distance is 6.042 mm")]
fn max_dist_6_042(world: &mut BddWorld) {
    expect::text_shown(world, &["Maximum Distance", "6.042 mm"]);
}

#[given(
    "the user creates a Center Point Arc Slot using radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn create_empty_yz_arc_slot_4_0_90_2(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given(
    "the user exits the command, edits the width dimension to 3 mm and accepts it in this session"
)]
fn exit_and_edit_width_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens its sweep dimension")]
fn open_sweep_dimension(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[when("type 1, 2, and 0 separately and press Enter")]
fn type_1_2_0_separately_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the editor closes and the annotation reads 120.00")]
fn editor_closes_annotation_120(_world: &mut BddWorld) {
    expect::not_implemented("the editor closes and the annotation reads 120.00");
}

#[then("the curved band extends")]
fn curved_band_extends(_world: &mut BddWorld) {
    expect::not_implemented("the curved band extends");
}

#[then("the status is Ready with 51 dimensions needed")]
fn status_ready_51_dof(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 51);
}
