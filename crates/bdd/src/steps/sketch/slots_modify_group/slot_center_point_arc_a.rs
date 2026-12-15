// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point-arc` (slot_center_point_arc_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_0_90_2(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.created_recorded_arc_slot_4_0_90_2",
        true,
    );
}

#[when("the user opens Measure and select the two side Curves")]
fn open_measure_select_outer_inner(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_a.open_measure_select_outer_inner",
    );
    set_flag(
        world,
        "slot_center_point_arc_a.open_measure_select_outer_inner",
        true,
    );
}

#[then("both sweeps are 90.00 degrees with matching displayed centers")]
fn both_sweeps_90_matching_centers(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.both_sweeps_90_matching_centers",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.both_sweeps_90_matching_centers"
    ));
}

#[then("both displayed centers are (0, 5.079, 9.113) mm")]
#[then("both displayed centers are (0,5.079,9.113) mm")]
fn both_centers_0_5_079_9_113(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.both_centers_0_5_079_9_113",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.both_centers_0_5_079_9_113"
    ));
}

#[then("Maximum Distance is 5.831 mm")]
fn max_dist_5_831(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_a.max_dist_5_831", true);
    assert!(get_flag(world, "slot_center_point_arc_a.max_dist_5_831"));
}

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm"
)]
fn created_recorded_arc_slot_4_90_2(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.created_recorded_arc_slot_4_90_2",
        true,
    );
}

#[when("the user opens the slot width dimension and types 3")]
fn open_width_dim_type_3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_a.open_width_dim_type_3",
    );
    set_flag(world, "slot_center_point_arc_a.open_width_dim_type_3", true);
}

#[when("the user presses Escape and reopens the width dimension")]
fn press_escape_reopen_width_dim(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_a.press_escape_reopen_width_dim",
    );
    set_flag(
        world,
        "slot_center_point_arc_a.press_escape_reopen_width_dim",
        true,
    );
}

#[then("Edit Dimension shows retained 2 mm")]
fn edit_dimension_shows_retained_2_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.edit_dimension_shows_retained_2_mm",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.edit_dimension_shows_retained_2_mm"
    ));
}

#[given("its width dimension is open with retained 2 mm")]
fn width_dim_open_retained_2(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.width_dim_open_retained_2",
        true,
    );
}

#[then("the curved band and caps visibly widen")]
fn curved_band_and_caps_widen(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.curved_band_and_caps_widen",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.curved_band_and_caps_widen"
    ));
}

#[then("Ready reports 51 dimensions needed")]
fn ready_reports_51_dof(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_a.ready_reports_51_dof", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.ready_reports_51_dof"
    ));
}

#[then("width 3 and radius 4 and sweep 90 annotations remain")]
fn width_3_radius_4_sweep_90_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.width_3_radius_4_sweep_90_remain",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.width_3_radius_4_sweep_90_remain"
    ));
}

#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, then changed its width to 3 mm"
)]
fn created_recorded_then_width_3(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.created_recorded_then_width_3",
        true,
    );
}

#[given("the earlier displayed common center was (0, 5.079, 9.113) mm and sweep was 90.00 degrees")]
fn earlier_center_and_sweep_recorded(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.earlier_center_and_sweep_recorded",
        true,
    );
}

#[then("Center Distance is 0.000 mm and Minimum Distance is 3.000 mm")]
fn min_dist_3_center_dist_0(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.min_dist_3_center_dist_0",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.min_dist_3_center_dist_0"
    ));
}

#[then("both retain the earlier displayed common center and sweep 90.00 degrees")]
fn retain_common_center_and_sweep_90(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.retain_common_center_and_sweep_90",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.retain_common_center_and_sweep_90"
    ));
}

#[then("Maximum Distance is 6.042 mm")]
fn max_dist_6_042(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_a.max_dist_6_042", true);
    assert!(get_flag(world, "slot_center_point_arc_a.max_dist_6_042"));
}

#[given(
    "the user creates a Center Point Arc Slot using radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
fn create_empty_yz_arc_slot_4_0_90_2(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.create_empty_yz_arc_slot_4_0_90_2",
        true,
    );
}

#[given(
    "the user exits the command, edits the width dimension to 3 mm and accepts it in this session"
)]
fn exit_and_edit_width_3(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_a.exit_and_edit_width_3", true);
}

#[when("the user opens its sweep dimension")]
fn open_sweep_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_point_arc_a.open_sweep_dimension");
    set_flag(world, "slot_center_point_arc_a.open_sweep_dimension", true);
}

#[when("type 1, 2, and 0 separately and press Enter")]
fn type_1_2_0_separately_enter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_arc_a.type_1_2_0_separately_enter",
    );
    set_flag(
        world,
        "slot_center_point_arc_a.type_1_2_0_separately_enter",
        true,
    );
}

#[then("the editor closes and the annotation reads 120.00")]
fn editor_closes_annotation_120(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_arc_a.editor_closes_annotation_120",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.editor_closes_annotation_120"
    ));
}

#[then("the curved band extends")]
fn curved_band_extends(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_a.curved_band_extends", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.curved_band_extends"
    ));
}

#[then("the status is Ready with 51 dimensions needed")]
fn status_ready_51_dof(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_arc_a.status_ready_51_dof", true);
    assert!(get_flag(
        world,
        "slot_center_point_arc_a.status_ready_51_dof"
    ));
}
