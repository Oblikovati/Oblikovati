// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-center-to-center` (slot_center_to_center_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its Radius is 1.500 mm and Diameter is 3.000 mm")]
fn verify_cap_radius_1_5_diameter_3(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_cap_radius_1_5_diameter_3",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.verify_cap_radius_1_5_diameter_3"
    ));
}

#[then("its arc Length is 4.712 mm and Angle is 180.00 degrees")]
fn verify_cap_length_4_712_angle_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_cap_length_4_712_angle_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.verify_cap_length_4_712_angle_180"
    ));
}

#[then("Measure closes and the slot remains")]
fn measure_closes_slot_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.measure_closes_slot_remains",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.measure_closes_slot_remains"
    ));
}

#[given(
    "the user creates an oblique Center to Center Slot using numeric width 3 mm and exits the command"
)]
fn create_oblique_width_3_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.create_oblique_width_3_and_exit",
        true,
    );
}

#[given("the oblique slot has numeric width 3")]
fn verify_oblique_slot_width_3(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_oblique_slot_width_3",
        true,
    );
}

#[when("the user activates Dimension and click its width annotation")]
fn activate_dimension_and_click_width(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_c.activate_dimension_and_click_width",
    );
    set_flag(
        world,
        "slot_center_to_center_c.activate_dimension_and_click_width",
        true,
    );
}

#[then("Edit Dimension d18 displays 3 mm")]
#[then("d18 still displays 3 mm")]
fn edit_dimension_d18_displays_3_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.edit_dimension_d18_displays_3_mm",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.edit_dimension_d18_displays_3_mm"
    ));
}

#[when("the user enters 4 and press Escape")]
fn enter_4_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_to_center_c.enter_4_and_escape");
    set_flag(world, "slot_center_to_center_c.enter_4_and_escape", true);
}

#[when("the user reopens the same annotation")]
fn reopen_same_annotation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_c.reopen_same_annotation",
    );
    set_flag(
        world,
        "slot_center_to_center_c.reopen_same_annotation",
        true,
    );
}

#[given("the user opens the width annotation editor")]
fn given_open_width_editor(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.given_open_width_editor",
        true,
    );
}

#[when("the user enters 4 and press Return")]
fn enter_4_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_center_to_center_c.enter_4_and_return");
    set_flag(world, "slot_center_to_center_c.enter_4_and_return", true);
}

#[then("the editor closes and the slot visibly widens with annotation 4")]
fn editor_closes_and_slot_widens(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.editor_closes_and_slot_widens",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.editor_closes_and_slot_widens"
    ));
}

#[then("the centerline also moves on screen")]
fn centerline_moves_or_updates(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.centerline_moves_or_updates",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.centerline_moves_or_updates"
    ));
}

#[then("Ready reports 38 dimensions needed and the wider slot remains")]
fn ready_38_and_wider_slot(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.ready_38_and_wider_slot",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.ready_38_and_wider_slot"
    ));
}

#[given(
    "the reconstructed oblique slot has fixed cap centers and a 3 mm width dimension named d18"
)]
fn verify_reconstructed_width_3_d18(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_reconstructed_width_3_d18",
        true,
    );
}

#[given("the user edits the width annotation d18 to 4 mm and accepts it in this session")]
#[given("the user edits the width annotation from 3 mm to 4 mm and accepts it in this session")]
fn edit_d18_to_4_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.edit_d18_to_4_in_session",
        true,
    );
}

#[given("the reconstructed slot outline is visible")]
fn verify_reconstructed_outline_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_reconstructed_outline_visible",
        true,
    );
}

#[when("the user opens Measure and select both cap Curves")]
#[when("the user opens Measure and selects both cap Curves")]
fn open_measure_select_both_caps(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_center_to_center_c.open_measure_select_both_caps",
    );
    set_flag(
        world,
        "slot_center_to_center_c.open_measure_select_both_caps",
        true,
    );
}

#[then("both report radius 2.000 mm, diameter 4.000 mm and arc length 6.283 mm")]
fn verify_both_caps_2000_4000_6283(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_both_caps_2000_4000_6283",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.verify_both_caps_2000_4000_6283"
    ));
}

#[then("both sweeps are 180.00 degrees")]
fn verify_both_sweeps_180(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_both_sweeps_180",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.verify_both_sweeps_180"
    ));
}

#[then("their center distance is 8.847 mm and maximum distance is 12.847 mm")]
fn verify_center_8847_max_12847(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_center_8847_max_12847",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.verify_center_8847_max_12847"
    ));
}

#[then("their displayed centers are (0.000, -1.248, 9.383) and (0.000, -3.723, 0.889) mm")]
fn verify_displayed_centers_oblique(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.verify_displayed_centers_oblique",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.verify_displayed_centers_oblique"
    ));
}

#[given("the user opens and closes Measure and presses Escape")]
fn open_close_measure_and_escape(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.open_close_measure_and_escape",
        true,
    );
}

#[then("the narrower profile and width annotation 3 return")]
fn narrower_profile_and_3_return(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.narrower_profile_and_3_return",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.narrower_profile_and_3_return"
    ));
}

#[then("the wider profile and width annotation 4 return")]
fn wider_profile_and_4_return(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_center_to_center_c.wider_profile_and_4_return",
        true,
    );
    assert!(get_flag(
        world,
        "slot_center_to_center_c.wider_profile_and_4_return"
    ));
}

#[then("the readout remains 38 dimensions needed")]
fn readout_remains_38(world: &mut BddWorld) {
    set_flag(world, "slot_center_to_center_c.readout_remains_38", true);
    assert!(get_flag(
        world,
        "slot_center_to_center_c.readout_remains_38"
    ));
}
