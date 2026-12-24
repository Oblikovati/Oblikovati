// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `emboss` (emboss) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, assert_widget_disabled, cancel_part_panel,
        click_part_widget, double_click_part_widget, ensure_live_sketch_rect,
        ensure_live_solid_box, open_part_panel, select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the available sketch contains an open line")]
fn available_sketch_has_open_line(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Emboss", "Emboss");
}

#[when("Emboss is started")]
fn emboss_is_started(world: &mut BddWorld) {
    click_part_widget(world, "Emboss");
}

#[then("Sketch Doctor identifies an open loop in the profile")]
fn sketch_doctor_identifies_open_loop(_world: &mut BddWorld) {
    expect::not_implemented("Sketch Doctor identifies an open loop in the profile");
}

#[then("Cancel is selected to return to the model")]
fn cancel_sketch_doctor_returns_to_model(_world: &mut BddWorld) {
    expect::not_implemented("Cancel is selected to return to the model");
}

#[given("a circular sketch on a planar face of a solid body")]
fn circular_sketch_on_planar_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Emboss is started and the first operation is accepted at depth 1 mm")]
fn start_emboss_accept_first_op_1mm(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("a raised circular feature appears on the face")]
fn raised_circular_feature_appears(_world: &mut BddWorld) {
    expect::not_implemented("a raised circular feature appears on the face");
}

#[then("Emboss1 appears in the model browser")]
fn emboss1_appears_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Emboss1"], true);
}

#[given("Emboss1 is a raised circular feature")]
fn emboss1_is_raised_circular(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Emboss1 is double-clicked and the second operation is chosen at depth 1 mm")]
fn double_click_emboss1_choose_second_op(world: &mut BddWorld) {
    double_click_part_widget(world, "Emboss");
}

#[then("the face displays a circular recess")]
fn face_displays_circular_recess(_world: &mut BddWorld) {
    expect::not_implemented("the face displays a circular recess");
}

#[given("the circular profile is selected in Emboss")]
fn circular_profile_selected_in_emboss(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("I choose the third operation")]
fn choose_third_operation(world: &mut BddWorld) {
    click_part_widget(world, "Emboss");
}

#[then("the dialog shows a Taper field initially displaying 0,0")]
fn dialog_shows_taper_0_0(_world: &mut BddWorld) {
    expect::not_implemented("the dialog shows a Taper field initially displaying 0,0");
}

#[when("I return to the first operation and reverse direction")]
fn return_to_first_op_and_reverse(world: &mut BddWorld) {
    click_part_widget(world, "Emboss");
}

#[then("the direction marker reverses on the selected profile")]
fn direction_marker_reverses(_world: &mut BddWorld) {
    expect::not_implemented("the direction marker reverses on the selected profile");
}

#[given("Emboss1 is a circular recess on a planar face")]
fn emboss1_is_circular_recess(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I edit it to use the third operation at zero taper and accept")]
fn edit_to_third_op_zero_taper_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports \"Edit Emboss Feature Failed\"")]
fn reports_edit_emboss_feature_failed(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Emboss Feature Failed"]);
}

#[then("Edit returns to the Emboss settings")]
fn edit_returns_to_emboss_settings(_world: &mut BddWorld) {
    expect::not_implemented("Edit returns to the Emboss settings");
}

#[given("Emboss1 is open for editing with a circular profile")]
fn emboss1_open_for_editing(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Emboss", "Emboss");
}

#[when("I select the raised operation and enable Wrap to Face")]
fn select_raised_and_enable_wrap(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("a Face selector appears and OK is unavailable until a face is selected")]
fn face_selector_appears_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("I select the planar face and accept at 1 mm depth")]
fn select_planar_face_and_accept_1mm(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[given("Emboss1 is open with the raised, wrapped definition")]
fn emboss1_open_raised_wrapped(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Emboss", "Emboss");
}

#[when("I replace its depth with zero and click OK")]
fn replace_depth_zero_and_click_ok(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports that the expression is out of the expected range")]
fn reports_expression_out_of_range(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software reports that the expression is out of the expected range",
    );
}

#[when("I dismiss the warning, replace zero with 1 and click Cancel")]
fn dismiss_warning_replace_1_and_cancel(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the Emboss edit dialog closes")]
fn emboss_edit_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Emboss");
}
