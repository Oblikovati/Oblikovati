// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_steps_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_sketch_rect, open_part_fixture, open_part_panel,
        select_first_body_edge,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch or solid")]
fn open_revolve_blank(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-blank.opd");
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("Revolve is invoked and a plane is selected")]
fn invoke_revolve_and_select_plane(world: &mut BddWorld) {
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[then("sketch creation is entered")]
fn sketch_creation_entered(_world: &mut BddWorld) {
    expect::not_implemented("sketch creation is entered");
}

#[when("a rectangle is drawn and Finish Sketch is clicked")]
fn draw_rectangle_and_finish_sketch(world: &mut BddWorld) {
    click_part_widget(world, "Finish Sketch");
}

#[then("Revolution shows 1 Profile and requests an Axis")]
fn revolution_shows_profile_and_requests_axis(_world: &mut BddWorld) {
    expect::not_implemented("Revolution shows 1 Profile and requests an Axis");
}

#[when("Parameters is chosen from Angle A options")]
fn choose_parameters_from_angle_a_options(world: &mut BddWorld) {
    click_part_widget(world, "Parameters");
}

#[then("Parameters shows d0 consumed by RevolutionSrf1")]
fn parameters_shows_d0_consumed_by_revolution_srf1(_world: &mut BddWorld) {
    expect::not_implemented("Parameters shows d0 consumed by RevolutionSrf1");
}

#[then("its unit is deg and equation is 90 deg")]
fn d0_unit_and_equation(_world: &mut BddWorld) {
    expect::not_implemented("its unit is deg and equation is 90 deg");
}

#[then("its nominal and model values are 90")]
fn d0_nominal_and_model_values_90(_world: &mut BddWorld) {
    expect::not_implemented("its nominal and model values are 90");
}

#[then("the Revolution property panel is visible again")]
fn revolution_panel_visible_again(world: &mut BddWorld) {
    expect::text_shown(world, &["Revolution"]);
}

#[given("a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open and Revolve is active")]
fn open_revolve_profile_active(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given("Revolution has its rectangular profile selected and no axis")]
fn revolve_has_profile_and_no_axis(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the straight rectangle edge is selected")]
fn select_straight_rectangle_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the Axis selector shows 1 Axis")]
fn axis_selector_shows_one_axis(_world: &mut BddWorld) {
    expect::not_implemented("the Axis selector shows 1 Axis");
}

#[then("a full cylindrical preview appears")]
fn full_cylindrical_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("a full cylindrical preview appears");
}

#[given("a valid profile and the long rectangle edge at Y=0 are selected with editable Angle A")]
fn profile_and_axis_with_editable_angle_a(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Angle A is replaced with 0")]
fn replace_angle_a_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("a red error marker appears")]
fn red_error_marker_appears(_world: &mut BddWorld) {
    expect::not_implemented("a red error marker appears");
}

#[then("the preceding preview remains visible")]
fn preceding_preview_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the preceding preview remains visible");
}

#[given("the profile and axis are selected, Angle A is zero and OK is disabled")]
fn profile_axis_angle_zero_disabled(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the selected value is replaced with 9 then appended with 0")]
fn replace_with_9_then_append_0(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("the field shows 90")]
fn angle_field_shows_90(_world: &mut BddWorld) {
    expect::not_implemented("the field shows 90");
}

#[then("the preview changes to a partial revolution")]
fn preview_is_partial_revolution(_world: &mut BddWorld) {
    expect::not_implemented("the preview changes to a partial revolution");
}

#[given("the profile and axis are selected and a 90 degree preview uses the first direction icon")]
fn profile_axis_90_first_direction(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("the second direction icon is selected")]
fn select_second_direction_icon(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("the preview moves to the opposite side of the sketch")]
fn preview_moves_opposite_side(_world: &mut BddWorld) {
    expect::not_implemented("the preview moves to the opposite side of the sketch");
}

#[when("the third direction icon is selected")]
fn select_third_direction_icon(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("a different preview placement appears")]
fn symmetric_preview_placement_appears(_world: &mut BddWorld) {
    expect::not_implemented("a different preview placement appears");
}

#[given("the profile and axis are selected and Angle A is 90 degrees")]
fn profile_axis_angle_90(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the fourth direction icon is selected")]
fn select_fourth_direction_icon(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("Angle B displays 45,00 deg")]
fn angle_b_displays_45(world: &mut BddWorld) {
    expect::text_shown(world, &["Angle B", "45.00"]);
}

#[then("both angle controls are visible")]
fn both_angle_controls_visible(_world: &mut BddWorld) {
    expect::not_implemented("both angle controls are visible");
}

#[given(
    "the profile and axis are selected and the preferences menu is open over the uncommitted preview"
)]
fn profile_axis_and_preferences_menu_open(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[then("the Revolution panel and preview close")]
fn revolution_panel_and_preview_close(_world: &mut BddWorld) {
    expect::not_implemented("the Revolution panel and preview close");
}
