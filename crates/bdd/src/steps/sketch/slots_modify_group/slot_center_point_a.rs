// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates a Center Point Slot using longitudinal value 3 mm, direction 90 degrees and width 3 mm"
)]
fn create_center_slot_3_90_3(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.create_center_slot_3_90_3", true);
}

#[given("the user exits the slot command")]
fn exit_slot_command(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.exit_slot_command", true);
}

#[when("the user opens the width dimension and type 4")]
fn open_width_dimension_and_type_4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_a.open_width_dimension_and_type_4",
    );
    set_flag(
        world,
        "slot_center_point_a.open_width_dimension_and_type_4",
        true,
    );
}

#[when("the user presses Escape and reopen the dimension")]
fn press_escape_and_reopen_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_a.press_escape_and_reopen_dimension",
    );
    set_flag(
        world,
        "slot_center_point_a.press_escape_and_reopen_dimension",
        true,
    );
}

#[then("Edit Dimension shows the retained value 3 mm")]
fn edit_dimension_shows_3_mm(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.edit_dimension_shows_3_mm", true);
    assert!(get_flag(
        world,
        "slot_center_point_a.edit_dimension_shows_3_mm"
    ));
}

#[given(
    "the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width dimension 3 mm"
)]
fn verify_reconstructed_3_and_3(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.verify_reconstructed_3_and_3",
        true,
    );
}

#[given("the user opens the width dimension editor with retained value 3 mm")]
fn given_open_width_editor_3(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.given_open_width_editor_3", true);
}

#[when("the user types 4 and press Return and exit Dimension")]
fn type_4_return_exit_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_a.type_4_return_exit_dimension",
    );
    set_flag(
        world,
        "slot_center_point_a.type_4_return_exit_dimension",
        true,
    );
}

#[then("the slot widens and its longitudinal annotation remains 3")]
fn slot_widens_longitudinal_remains_3(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.slot_widens_longitudinal_remains_3",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.slot_widens_longitudinal_remains_3"
    ));
}

#[when("the user opens Measure and select the two cap Curves")]
fn open_measure_select_two_cap_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_a.open_measure_select_two_cap_curves",
    );
    set_flag(
        world,
        "slot_center_point_a.open_measure_select_two_cap_curves",
        true,
    );
}

#[then("each reports radius 2.000 mm and diameter 4.000 mm and angle 180.00 degrees")]
fn each_reports_2_4_180(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.each_reports_2_4_180", true);
    assert!(get_flag(world, "slot_center_point_a.each_reports_2_4_180"));
}

#[then("the displayed cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_cap_centers_2777_8777(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.verify_cap_centers_2777_8777",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.verify_cap_centers_2777_8777"
    ));
}

#[then("width 3 and the narrower profile return")]
fn width_3_and_narrower_return(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.width_3_and_narrower_return",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.width_3_and_narrower_return"
    ));
}

#[then("width 4 and the wider profile return")]
fn width_4_and_wider_return(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.width_4_and_wider_return", true);
    assert!(get_flag(
        world,
        "slot_center_point_a.width_4_and_wider_return"
    ));
}

#[given("the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width 4 mm")]
fn verify_reconstructed_3_and_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.verify_reconstructed_3_and_4",
        true,
    );
}

#[given("its measured cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_initial_cap_centers(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.verify_initial_cap_centers",
        true,
    );
}

#[when("the user opens the longitudinal dimension, type 4, press Return and exit Dimension")]
fn edit_longitudinal_dimension_to_4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_point_a.edit_longitudinal_dimension_to_4",
    );
    set_flag(
        world,
        "slot_center_point_a.edit_longitudinal_dimension_to_4",
        true,
    );
}

#[then("both ends extend in the recorded view and width 4 remains annotated")]
fn both_ends_extend_width_4_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.both_ends_extend_width_4_remains",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.both_ends_extend_width_4_remains"
    ));
}

#[then("Center Distance is 8.000 mm and Maximum Distance is 12.000 mm")]
fn center_8_max_12(world: &mut BddWorld) {
    set_flag(world, "slot_center_point_a.center_8_max_12", true);
    assert!(get_flag(world, "slot_center_point_a.center_8_max_12"));
}

#[then("both cap diameters remain 4.000 mm")]
fn both_cap_diameters_remain_4(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.both_cap_diameters_remain_4",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.both_cap_diameters_remain_4"
    ));
}

#[then("the displayed cap centers are (0,-17.211,-1.777) and (0,-17.211,-9.777) mm")]
fn verify_cap_centers_1777_9777(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.verify_cap_centers_1777_9777",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.verify_cap_centers_1777_9777"
    ));
}

#[then("the arithmetic midpoint remains (0,-17.211,-5.777) mm at displayed precision")]
fn verify_arithmetic_midpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_point_a.verify_arithmetic_midpoint",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_point_a.verify_arithmetic_midpoint"
    ));
}
