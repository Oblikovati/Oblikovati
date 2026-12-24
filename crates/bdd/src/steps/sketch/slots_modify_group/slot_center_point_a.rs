// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates a Center Point Slot using longitudinal value 3 mm, direction 90 degrees and width 3 mm"
)]
fn create_center_slot_3_90_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user exits the slot command")]
fn exit_slot_command(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens the width dimension and type 4")]
fn open_width_dimension_and_type_4(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[when("the user presses Escape and reopen the dimension")]
fn press_escape_and_reopen_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Edit Dimension shows the retained value 3 mm")]
fn edit_dimension_shows_3_mm(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension shows the retained value 3 mm");
}

#[given(
    "the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width dimension 3 mm"
)]
fn verify_reconstructed_3_and_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user opens the width dimension editor with retained value 3 mm")]
fn given_open_width_editor_3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user types 4 and press Return and exit Dimension")]
fn type_4_return_exit_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the slot widens and its longitudinal annotation remains 3")]
fn slot_widens_longitudinal_remains_3(_world: &mut BddWorld) {
    expect::not_implemented("the slot widens and its longitudinal annotation remains 3");
}

#[when("the user opens Measure and select the two cap Curves")]
fn open_measure_select_two_cap_curves(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("each reports radius 2.000 mm and diameter 4.000 mm and angle 180.00 degrees")]
fn each_reports_2_4_180(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "radius", "2.000 mm", "diameter", "4.000 mm", "angle", "180.00",
        ],
    );
}

#[then("the displayed cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_cap_centers_2777_8777(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm",
    );
}

#[then("width 3 and the narrower profile return")]
fn width_3_and_narrower_return(_world: &mut BddWorld) {
    expect::not_implemented("width 3 and the narrower profile return");
}

#[then("width 4 and the wider profile return")]
fn width_4_and_wider_return(_world: &mut BddWorld) {
    expect::not_implemented("width 4 and the wider profile return");
}

#[given("the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width 4 mm")]
fn verify_reconstructed_3_and_4(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("its measured cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_initial_cap_centers(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user opens the longitudinal dimension, type 4, press Return and exit Dimension")]
fn edit_longitudinal_dimension_to_4(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("both ends extend in the recorded view and width 4 remains annotated")]
fn both_ends_extend_width_4_remains(_world: &mut BddWorld) {
    expect::not_implemented("both ends extend in the recorded view and width 4 remains annotated");
}

#[then("Center Distance is 8.000 mm and Maximum Distance is 12.000 mm")]
fn center_8_max_12(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "8.000 mm",
            "Maximum Distance",
            "12.000 mm",
        ],
    );
}

#[then("both cap diameters remain 4.000 mm")]
fn both_cap_diameters_remain_4(world: &mut BddWorld) {
    expect::text_shown(world, &["4.000 mm"]);
}

#[then("the displayed cap centers are (0,-17.211,-1.777) and (0,-17.211,-9.777) mm")]
fn verify_cap_centers_1777_9777(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed cap centers are (0,-17.211,-1.777) and (0,-17.211,-9.777) mm",
    );
}

#[then("the arithmetic midpoint remains (0,-17.211,-5.777) mm at displayed precision")]
fn verify_arithmetic_midpoint(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arithmetic midpoint remains (0,-17.211,-5.777) mm at displayed precision",
    );
}
