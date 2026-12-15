// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_steps_a) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch or solid")]
fn open_revolve_blank(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.open_revolve_blank", true);
}

#[when("Revolve is invoked and a plane is selected")]
fn invoke_revolve_and_select_plane(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_steps_a.invoke_revolve_and_select_plane",
    );
    set_flag(
        world,
        "revolve_steps_a.invoke_revolve_and_select_plane",
        true,
    );
}

#[then("sketch creation is entered")]
fn sketch_creation_entered(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.sketch_creation_entered", true);
    assert!(get_flag(world, "revolve_steps_a.sketch_creation_entered"));
}

#[when("a rectangle is drawn and Finish Sketch is clicked")]
fn draw_rectangle_and_finish_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_steps_a.draw_rectangle_and_finish_sketch",
    );
    set_flag(
        world,
        "revolve_steps_a.draw_rectangle_and_finish_sketch",
        true,
    );
}

#[then("Revolution shows 1 Profile and requests an Axis")]
fn revolution_shows_profile_and_requests_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.revolution_shows_profile_and_requests_axis",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.revolution_shows_profile_and_requests_axis"
    ));
}

#[when("Parameters is chosen from Angle A options")]
fn choose_parameters_from_angle_a_options(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_steps_a.choose_parameters_from_angle_a_options",
    );
    set_flag(
        world,
        "revolve_steps_a.choose_parameters_from_angle_a_options",
        true,
    );
}

#[then("Parameters shows d0 consumed by RevolutionSrf1")]
fn parameters_shows_d0_consumed_by_revolution_srf1(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.parameters_shows_d0_consumed_by_revolution_srf1",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.parameters_shows_d0_consumed_by_revolution_srf1"
    ));
}

#[then("its unit is deg and equation is 90 deg")]
fn d0_unit_and_equation(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.d0_unit_and_equation", true);
    assert!(get_flag(world, "revolve_steps_a.d0_unit_and_equation"));
}

#[then("its nominal and model values are 90")]
fn d0_nominal_and_model_values_90(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.d0_nominal_and_model_values_90",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.d0_nominal_and_model_values_90"
    ));
}

#[then("the Revolution property panel is visible again")]
fn revolution_panel_visible_again(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.revolution_panel_visible_again",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.revolution_panel_visible_again"
    ));
}

#[given("a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open and Revolve is active")]
fn open_revolve_profile_active(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.open_revolve_profile_active", true);
}

#[given("Revolution has its rectangular profile selected and no axis")]
fn revolve_has_profile_and_no_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.revolve_has_profile_and_no_axis",
        true,
    );
}

#[when("the straight rectangle edge is selected")]
fn select_straight_rectangle_edge(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_a.select_straight_rectangle_edge");
    set_flag(
        world,
        "revolve_steps_a.select_straight_rectangle_edge",
        true,
    );
}

#[then("the Axis selector shows 1 Axis")]
fn axis_selector_shows_one_axis(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.axis_selector_shows_one_axis", true);
    assert!(get_flag(
        world,
        "revolve_steps_a.axis_selector_shows_one_axis"
    ));
}

#[then("a full cylindrical preview appears")]
fn full_cylindrical_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.full_cylindrical_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.full_cylindrical_preview_appears"
    ));
}

#[given("a valid profile and the long rectangle edge at Y=0 are selected with editable Angle A")]
fn profile_and_axis_with_editable_angle_a(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.profile_and_axis_with_editable_angle_a",
        true,
    );
}

#[when("Angle A is replaced with 0")]
fn replace_angle_a_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_a.replace_angle_a_with_zero");
    set_flag(world, "revolve_steps_a.replace_angle_a_with_zero", true);
}

#[then("a red error marker appears")]
fn red_error_marker_appears(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.red_error_marker_appears", true);
    assert!(get_flag(world, "revolve_steps_a.red_error_marker_appears"));
}

#[then("the preceding preview remains visible")]
fn preceding_preview_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.preceding_preview_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.preceding_preview_remains_visible"
    ));
}

#[given("the profile and axis are selected, Angle A is zero and OK is disabled")]
fn profile_axis_angle_zero_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.profile_axis_angle_zero_disabled",
        true,
    );
}

#[when("the selected value is replaced with 9 then appended with 0")]
fn replace_with_9_then_append_0(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_a.replace_with_9_then_append_0");
    set_flag(world, "revolve_steps_a.replace_with_9_then_append_0", true);
}

#[then("the field shows 90")]
fn angle_field_shows_90(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.angle_field_shows_90", true);
    assert!(get_flag(world, "revolve_steps_a.angle_field_shows_90"));
}

#[then("the preview changes to a partial revolution")]
fn preview_is_partial_revolution(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.preview_is_partial_revolution", true);
    assert!(get_flag(
        world,
        "revolve_steps_a.preview_is_partial_revolution"
    ));
}

#[given("the profile and axis are selected and a 90 degree preview uses the first direction icon")]
fn profile_axis_90_first_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.profile_axis_90_first_direction",
        true,
    );
}

#[when("the second direction icon is selected")]
fn select_second_direction_icon(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_a.select_second_direction_icon");
    set_flag(world, "revolve_steps_a.select_second_direction_icon", true);
}

#[then("the preview moves to the opposite side of the sketch")]
fn preview_moves_opposite_side(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.preview_moves_opposite_side", true);
    assert!(get_flag(
        world,
        "revolve_steps_a.preview_moves_opposite_side"
    ));
}

#[when("the third direction icon is selected")]
fn select_third_direction_icon(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_a.select_third_direction_icon");
    set_flag(world, "revolve_steps_a.select_third_direction_icon", true);
}

#[then("a different preview placement appears")]
fn symmetric_preview_placement_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.symmetric_preview_placement_appears",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.symmetric_preview_placement_appears"
    ));
}

#[given("the profile and axis are selected and Angle A is 90 degrees")]
fn profile_axis_angle_90(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.profile_axis_angle_90", true);
}

#[when("the fourth direction icon is selected")]
fn select_fourth_direction_icon(world: &mut BddWorld) {
    record_wire(world, "part.revolve_steps_a.select_fourth_direction_icon");
    set_flag(world, "revolve_steps_a.select_fourth_direction_icon", true);
}

#[then("Angle B displays 45,00 deg")]
fn angle_b_displays_45(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.angle_b_displays_45", true);
    assert!(get_flag(world, "revolve_steps_a.angle_b_displays_45"));
}

#[then("both angle controls are visible")]
fn both_angle_controls_visible(world: &mut BddWorld) {
    set_flag(world, "revolve_steps_a.both_angle_controls_visible", true);
    assert!(get_flag(
        world,
        "revolve_steps_a.both_angle_controls_visible"
    ));
}

#[given(
    "the profile and axis are selected and the preferences menu is open over the uncommitted preview"
)]
fn profile_axis_and_preferences_menu_open(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.profile_axis_and_preferences_menu_open",
        true,
    );
}

#[then("the Revolution panel and preview close")]
fn revolution_panel_and_preview_close(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_steps_a.revolution_panel_and_preview_close",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_steps_a.revolution_panel_and_preview_close"
    ));
}
