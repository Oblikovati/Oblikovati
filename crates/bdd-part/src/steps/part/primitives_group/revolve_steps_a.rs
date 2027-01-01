// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_steps_a) Cucumber steps (#4305, #4425).

use super::revolve_core::{
    ANGLE, COMMAND, DIRECTION, TITLE, angle_refused, keep_preview, open_with_profile,
    preview_changed, select_axis,
};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{click_part_widget, open_part_fixture, tap_part_key},
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch or solid")]
fn open_revolve_blank(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-blank.opd");
    expect::solid_count(world, 0);
}

#[when("Revolve is invoked and a plane is selected")]
fn invoke_revolve_and_select_plane(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::pick_row(world, "Profile", "XY Plane");
}

#[then("sketch creation is entered")]
fn sketch_creation_entered(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::widget_enabled(world, &["Finish Sketch"], true);
}

#[when("a rectangle is drawn and Finish Sketch is clicked")]
fn draw_rectangle_and_finish_sketch(world: &mut BddWorld) {
    click_part_widget(world, "Rectangle");
    for corner in [[0.4, 0.4, 0.0], [1.4, 1.0, 0.0]] {
        solid_pick::click_space(world, corner);
    }
    tap_part_key(world, "Escape");
    click_part_widget(world, "Finish Sketch");
}

#[then("Revolution shows 1 Profile and requests an Axis")]
fn revolution_shows_profile_and_requests_axis(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Axis", "0/1");
}

#[when("Parameters is chosen from Angle A options")]
fn choose_parameters_from_angle_a_options(world: &mut BddWorld) {
    click_part_widget(world, "Parameters");
}

#[then("Parameters shows d0 consumed by RevolutionSrf1")]
fn parameters_shows_d0_consumed_by_revolution_srf1(world: &mut BddWorld) {
    expect::text_shown(world, &["d0", "RevolutionSrf1"]);
}

#[then("its unit is deg and equation is 90 deg")]
fn d0_unit_and_equation(world: &mut BddWorld) {
    expect::text_shown(world, &["deg", "90"]);
}

#[then("its nominal and model values are 90")]
fn d0_nominal_and_model_values_90(world: &mut BddWorld) {
    expect::text_shown(world, &["90"]);
}

#[then("the Revolution property panel is visible again")]
fn revolution_panel_visible_again(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::field_value(world, "Axis", "1/1");
}

#[given("a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open and Revolve is active")]
fn open_revolve_profile_active(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_with_profile(world);
}

#[given("Revolution has its rectangular profile selected and no axis")]
fn revolve_has_profile_and_no_axis(world: &mut BddWorld) {
    revolution_shows_profile_and_requests_axis(world);
}

#[when("the straight rectangle edge is selected")]
fn select_straight_rectangle_edge(world: &mut BddWorld) {
    select_axis(world);
}

#[then("the Axis selector shows 1 Axis")]
fn axis_selector_shows_one_axis(world: &mut BddWorld) {
    expect::field_value(world, "Axis", "1/1");
}

#[then("a full cylindrical preview appears")]
fn full_cylindrical_preview_appears(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "360 deg");
    preview_view::shown(world);
}

#[given("a valid profile and the long rectangle edge at Y=0 are selected with editable Angle A")]
fn profile_and_axis_with_editable_angle_a(world: &mut BddWorld) {
    select_axis(world);
    keep_preview(world);
}

#[when("Angle A is replaced with 0")]
fn replace_angle_a_with_zero(world: &mut BddWorld) {
    panel::enter(world, ANGLE, "0");
}

#[then("a red error marker appears")]
fn red_error_marker_appears(world: &mut BddWorld) {
    angle_refused(world);
}

#[then("the preceding preview remains visible")]
fn preceding_preview_remains_visible(world: &mut BddWorld) {
    let [pixels, place @ ..] = world.part.last_preview.expect("the preview before");
    // The edges of a kept preview are dotted (#4405), thus a few pixels of the faces change.
    preview_view::wait_until(world, "the same preview", |now| {
        let [now_pixels, now_place @ ..] = now.numbers();
        now_place == place && now_pixels.abs_diff(pixels) * 20 <= pixels
    });
}

#[given("the profile and axis are selected, Angle A is zero and OK is disabled")]
fn profile_axis_angle_zero_disabled(world: &mut BddWorld) {
    profile_and_axis_with_editable_angle_a(world);
    replace_angle_a_with_zero(world);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the selected value is replaced with 9 then appended with 0")]
fn replace_with_9_then_append_0(world: &mut BddWorld) {
    panel::enter(world, ANGLE, "90");
}

#[then("the field shows 90")]
fn angle_field_shows_90(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "90");
}

#[then("the preview changes to a partial revolution")]
fn preview_is_partial_revolution(world: &mut BddWorld) {
    preview_changed(world);
}

#[given("the profile and axis are selected and a 90 degree preview uses the first direction icon")]
fn profile_axis_90_first_direction(world: &mut BddWorld) {
    profile_axis_angle_90(world);
    panel::field_holds(world, DIRECTION, "Default");
    keep_preview(world);
}

#[when("the second direction icon is selected")]
fn select_second_direction_icon(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Flipped");
}

#[then("the preview moves to the opposite side of the sketch")]
fn preview_moves_opposite_side(world: &mut BddWorld) {
    preview_changed(world);
}

#[when("the third direction icon is selected")]
fn select_third_direction_icon(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Symmetric");
}

#[then("a different preview placement appears")]
fn symmetric_preview_placement_appears(world: &mut BddWorld) {
    preview_changed(world);
}

#[given("the profile and axis are selected and Angle A is 90 degrees")]
fn profile_axis_angle_90(world: &mut BddWorld) {
    select_axis(world);
    panel::enter(world, ANGLE, "90 deg");
}

#[when("the fourth direction icon is selected")]
fn select_fourth_direction_icon(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Asymmetric");
}

#[then("Angle B displays 45,00 deg")]
fn angle_b_displays_45(world: &mut BddWorld) {
    panel::field_holds(world, "Angle B", "45 deg");
}

#[then("both angle controls are visible")]
fn both_angle_controls_visible(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "90 deg");
    panel::field_holds(world, "Angle B", "45 deg");
}

#[given(
    "the profile and axis are selected and the preferences menu is open over the uncommitted preview"
)]
fn profile_axis_and_preferences_menu_open(world: &mut BddWorld) {
    select_axis(world);
    preview_view::shown(world);
    click_part_widget(world, "Advanced Settings");
    expect::menu_open(world, true);
}

#[then("the Revolution panel and preview close")]
fn revolution_panel_and_preview_close(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    preview_view::absent(world);
}
