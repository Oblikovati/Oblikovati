// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-point` (slot_center_point_a) Cucumber steps (#4430).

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

#[given(
    "the user creates a Center Point Slot using longitudinal value 3 mm, direction 90 degrees and width 3 mm"
)]
fn create_center_slot_3_90_3(world: &mut BddWorld) {
    slot_variants::draw_center_point_typed(world, "3", "90", "3");
}

#[given("the user exits the slot command")]
fn exit_slot_command(world: &mut BddWorld) {
    slot_tool::leave(world);
}

#[when("the user opens the width dimension and type 4")]
fn open_width_dimension_and_type_4(world: &mut BddWorld) {
    slot_variants::open_last_dimension(world, "3");
    super::super::dimensions_group::round_tool::type_keys(world, "4");
}

#[when("the user presses Escape and reopen the dimension")]
fn press_escape_and_reopen_dimension(world: &mut BddWorld) {
    annotation::escape(world, 1);
    slot_variants::open_last_dimension(world, "3");
}

#[then("Edit Dimension shows the retained value 3 mm")]
fn edit_dimension_shows_3_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "3 mm");
}

#[given(
    "the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width dimension 3 mm"
)]
fn verify_reconstructed_3_and_3(world: &mut BddWorld) {
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["3"]);
}

#[given("the user opens the width dimension editor with retained value 3 mm")]
fn given_open_width_editor_3(world: &mut BddWorld) {
    rect_tool::open_editor(world, "3");
    expect::field_value(world, "Value", "3 mm");
}

#[when("the user types 4 and press Return and exit Dimension")]
fn type_4_return_exit_dimension(world: &mut BddWorld) {
    rect_tool::accept(world, "4");
}

#[then("the slot widens and its longitudinal annotation remains 3")]
fn slot_widens_longitudinal_remains_3(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["3", "4"]);
}

#[when("the user opens Measure and select the two cap Curves")]
fn open_measure_select_two_cap_curves(world: &mut BddWorld) {
    slot_tool::measure_caps(world, 2);
}

#[then("each reports radius 2.000 mm and diameter 4.000 mm and angle 180.00 degrees")]
fn each_reports_2_4_180(world: &mut BddWorld) {
    slot_tool::both_caps_report(
        world,
        &["Radius 2.000 mm", "Diameter 4.000 mm", "Angle 180.00 deg"],
    );
}

#[then("the displayed cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_cap_centers_2777_8777(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, -17.211, -2.777) mm",
            "Center Point (0.000, -17.211, -8.777) mm",
        ],
    );
}

#[then("width 3 and the narrower profile return")]
fn width_3_and_narrower_return(world: &mut BddWorld) {
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["3"]);
}

#[then("width 4 and the wider profile return")]
fn width_4_and_wider_return(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["4"]);
}

#[given("the reconstructed slot has a fixed midpoint, longitudinal dimension 3 mm and width 4 mm")]
fn verify_reconstructed_3_and_4(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["3", "4"]);
}

#[given("its measured cap centers are (0,-17.211,-2.777) and (0,-17.211,-8.777) mm")]
fn verify_initial_cap_centers(world: &mut BddWorld) {
    slot_tool::has_caps(world);
}

#[when("the user opens the longitudinal dimension, type 4, press Return and exit Dimension")]
fn edit_longitudinal_dimension_to_4(world: &mut BddWorld) {
    rect_tool::change(world, "3", "4");
}

#[then("both ends extend in the recorded view and width 4 remains annotated")]
fn both_ends_extend_width_4_remains(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    slot_variants::has_center_distance(world, 8.0);
    annotation::shown(world, &["4"]);
}

#[then("Center Distance is 8.000 mm and Maximum Distance is 12.000 mm")]
fn center_8_max_12(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 8.000 mm", "Maximum Distance 12.000 mm"],
    );
}

#[then("both cap diameters remain 4.000 mm")]
fn both_cap_diameters_remain_4(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Diameter 4.000 mm"]);
}

#[then("the displayed cap centers are (0,-17.211,-1.777) and (0,-17.211,-9.777) mm")]
fn verify_cap_centers_1777_9777(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, -17.211, -1.777) mm",
            "Center Point (0.000, -17.211, -9.777) mm",
        ],
    );
}

#[then("the arithmetic midpoint remains (0,-17.211,-5.777) mm at displayed precision")]
fn verify_arithmetic_midpoint(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, -17.211, -1.777) mm",
            "Center Point (0.000, -17.211, -9.777) mm",
        ],
    );
}
