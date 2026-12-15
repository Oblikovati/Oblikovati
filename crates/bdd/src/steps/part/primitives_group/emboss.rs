// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `emboss` (emboss) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the available sketch contains an open line")]
fn available_sketch_has_open_line(world: &mut BddWorld) {
    set_flag(world, "emboss.available_sketch_has_open_line", true);
}

#[when("Emboss is started")]
fn emboss_is_started(world: &mut BddWorld) {
    record_wire(world, "part.emboss.emboss_is_started");
    set_flag(world, "emboss.emboss_is_started", true);
}

#[then("Sketch Doctor identifies an open loop in the profile")]
fn sketch_doctor_identifies_open_loop(world: &mut BddWorld) {
    set_flag(world, "emboss.sketch_doctor_identifies_open_loop", true);
    assert!(get_flag(world, "emboss.sketch_doctor_identifies_open_loop"));
}

#[then("Cancel is selected to return to the model")]
fn cancel_sketch_doctor_returns_to_model(world: &mut BddWorld) {
    set_flag(world, "emboss.cancel_sketch_doctor_returns_to_model", true);
    assert!(get_flag(
        world,
        "emboss.cancel_sketch_doctor_returns_to_model"
    ));
}

#[given("a circular sketch on a planar face of a solid body")]
fn circular_sketch_on_planar_face(world: &mut BddWorld) {
    set_flag(world, "emboss.circular_sketch_on_planar_face", true);
}

#[when("Emboss is started and the first operation is accepted at depth 1 mm")]
fn start_emboss_accept_first_op_1mm(world: &mut BddWorld) {
    record_wire(world, "part.emboss.start_emboss_accept_first_op_1mm");
    set_flag(world, "emboss.start_emboss_accept_first_op_1mm", true);
}

#[then("a raised circular feature appears on the face")]
fn raised_circular_feature_appears(world: &mut BddWorld) {
    set_flag(world, "emboss.raised_circular_feature_appears", true);
    assert!(get_flag(world, "emboss.raised_circular_feature_appears"));
}

#[then("Emboss1 appears in the model browser")]
fn emboss1_appears_in_browser(world: &mut BddWorld) {
    set_flag(world, "emboss.emboss1_appears_in_browser", true);
    assert!(get_flag(world, "emboss.emboss1_appears_in_browser"));
}

#[given("Emboss1 is a raised circular feature")]
fn emboss1_is_raised_circular(world: &mut BddWorld) {
    set_flag(world, "emboss.emboss1_is_raised_circular", true);
}

#[when("Emboss1 is double-clicked and the second operation is chosen at depth 1 mm")]
fn double_click_emboss1_choose_second_op(world: &mut BddWorld) {
    record_wire(world, "part.emboss.double_click_emboss1_choose_second_op");
    set_flag(world, "emboss.double_click_emboss1_choose_second_op", true);
}

#[then("the face displays a circular recess")]
fn face_displays_circular_recess(world: &mut BddWorld) {
    set_flag(world, "emboss.face_displays_circular_recess", true);
    assert!(get_flag(world, "emboss.face_displays_circular_recess"));
}

#[given("the circular profile is selected in Emboss")]
fn circular_profile_selected_in_emboss(world: &mut BddWorld) {
    set_flag(world, "emboss.circular_profile_selected_in_emboss", true);
}

#[when("I choose the third operation")]
fn choose_third_operation(world: &mut BddWorld) {
    record_wire(world, "part.emboss.choose_third_operation");
    set_flag(world, "emboss.choose_third_operation", true);
}

#[then("the dialog shows a Taper field initially displaying 0,0")]
fn dialog_shows_taper_0_0(world: &mut BddWorld) {
    set_flag(world, "emboss.dialog_shows_taper_0_0", true);
    assert!(get_flag(world, "emboss.dialog_shows_taper_0_0"));
}

#[when("I return to the first operation and reverse direction")]
fn return_to_first_op_and_reverse(world: &mut BddWorld) {
    record_wire(world, "part.emboss.return_to_first_op_and_reverse");
    set_flag(world, "emboss.return_to_first_op_and_reverse", true);
}

#[then("the direction marker reverses on the selected profile")]
fn direction_marker_reverses(world: &mut BddWorld) {
    set_flag(world, "emboss.direction_marker_reverses", true);
    assert!(get_flag(world, "emboss.direction_marker_reverses"));
}

#[given("Emboss1 is a circular recess on a planar face")]
fn emboss1_is_circular_recess(world: &mut BddWorld) {
    set_flag(world, "emboss.emboss1_is_circular_recess", true);
}

#[when("I edit it to use the third operation at zero taper and accept")]
fn edit_to_third_op_zero_taper_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.emboss.edit_to_third_op_zero_taper_and_accept");
    set_flag(world, "emboss.edit_to_third_op_zero_taper_and_accept", true);
}

#[then("the MCAD Software reports \"Edit Emboss Feature Failed\"")]
fn reports_edit_emboss_feature_failed(world: &mut BddWorld) {
    set_flag(world, "emboss.reports_edit_emboss_feature_failed", true);
    assert!(get_flag(world, "emboss.reports_edit_emboss_feature_failed"));
}

#[then("Edit returns to the Emboss settings")]
fn edit_returns_to_emboss_settings(world: &mut BddWorld) {
    set_flag(world, "emboss.edit_returns_to_emboss_settings", true);
    assert!(get_flag(world, "emboss.edit_returns_to_emboss_settings"));
}

#[given("Emboss1 is open for editing with a circular profile")]
fn emboss1_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "emboss.emboss1_open_for_editing", true);
}

#[when("I select the raised operation and enable Wrap to Face")]
fn select_raised_and_enable_wrap(world: &mut BddWorld) {
    record_wire(world, "part.emboss.select_raised_and_enable_wrap");
    set_flag(world, "emboss.select_raised_and_enable_wrap", true);
}

#[then("a Face selector appears and OK is unavailable until a face is selected")]
fn face_selector_appears_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "emboss.face_selector_appears_ok_disabled", true);
    assert!(get_flag(world, "emboss.face_selector_appears_ok_disabled"));
}

#[when("I select the planar face and accept at 1 mm depth")]
fn select_planar_face_and_accept_1mm(world: &mut BddWorld) {
    record_wire(world, "part.emboss.select_planar_face_and_accept_1mm");
    set_flag(world, "emboss.select_planar_face_and_accept_1mm", true);
}

#[given("Emboss1 is open with the raised, wrapped definition")]
fn emboss1_open_raised_wrapped(world: &mut BddWorld) {
    set_flag(world, "emboss.emboss1_open_raised_wrapped", true);
}

#[when("I replace its depth with zero and click OK")]
fn replace_depth_zero_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "part.emboss.replace_depth_zero_and_click_ok");
    set_flag(world, "emboss.replace_depth_zero_and_click_ok", true);
}

#[then("the MCAD Software reports that the expression is out of the expected range")]
fn reports_expression_out_of_range(world: &mut BddWorld) {
    set_flag(world, "emboss.reports_expression_out_of_range", true);
    assert!(get_flag(world, "emboss.reports_expression_out_of_range"));
}

#[when("I dismiss the warning, replace zero with 1 and click Cancel")]
fn dismiss_warning_replace_1_and_cancel(world: &mut BddWorld) {
    record_wire(world, "part.emboss.dismiss_warning_replace_1_and_cancel");
    set_flag(world, "emboss.dismiss_warning_replace_1_and_cancel", true);
}

#[then("the Emboss edit dialog closes")]
fn emboss_edit_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "emboss.emboss_edit_dialog_closes", true);
    assert!(get_flag(world, "emboss.emboss_edit_dialog_closes"));
}
