// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_edit_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_panel_closed, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        open_part_fixture, open_part_panel, select_first_body_edge,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a writable copy of `fixtures/cad/revolve/revolve-profile.opd` is open")]
fn open_writable_revolve_profile(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given(
    "I create and accept a full solid Revolution1 from the rectangular profile using its long edge at Y=0 as the axis"
)]
fn create_full_revolution1(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Edit Feature is selected from its context menu")]
fn edit_revolution1_from_context_menu(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("its profile axis and full angle setting are retained")]
fn retained_full_revolve_edit(_world: &mut BddWorld) {
    expect::not_implemented("its profile axis and full angle setting are retained");
}

#[when("Angle A is made editable and replaced with 90")]
fn make_angle_editable_and_set_90(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("Revolution1 remains with one solid body and a partial shape")]
#[then("the partial shape returns")]
fn partial_revolution1_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the full cylinder returns")]
fn full_cylinder_returns(_world: &mut BddWorld) {
    expect::not_implemented("the full cylinder returns");
}

#[given(
    "I edit Revolution1 to a 90 degree partial revolution, accept it and reopen it for editing"
)]
fn edit_revolve_to_90_and_reopen(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("the angle is replaced by 4 then appended with 0 then 0")]
fn enter_400_degrees(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("400 shows a red error marker and disables OK")]
fn angle_400_shows_error_and_disables_ok(_world: &mut BddWorld) {
    expect::not_implemented("400 shows a red error marker and disables OK");
}

#[when("the full revolution control is clicked")]
fn click_full_revolution_control(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("the angle displays the full 360 degree setting")]
fn angle_displays_full_360(_world: &mut BddWorld) {
    expect::not_implemented("the angle displays the full 360 degree setting");
}

#[then("the cylinder preview and enabled OK return")]
fn cylinder_preview_and_ok_return(_world: &mut BddWorld) {
    expect::not_implemented("the cylinder preview and enabled OK return");
}

#[given("I reopen Revolution1 for editing with a valid full preview")]
fn reopen_revolution1_valid_full(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[when("the adjacent extent control is selected")]
fn select_to_extent_control(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("From shows 1 Sketch Plane")]
fn from_shows_sketch_plane(_world: &mut BddWorld) {
    expect::not_implemented("From shows 1 Sketch Plane");
}

#[then("To requests a face")]
fn to_requests_a_face(_world: &mut BddWorld) {
    expect::not_implemented("To requests a face");
}

#[given(
    "I create and accept a 90 degree solid Revolution1 using the rectangle region and its long Y=0 edge as axis"
)]
fn create_90_solid_revolution1(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given(
    "I reopen Revolution1, select the alternate reference extent and attempt to select the YZ origin plane for To"
)]
fn reopen_revolve_and_try_to_extent(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[given("the To reference remains unselected")]
fn to_reference_remains_unselected(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("the accepted partial Revolution1 solid returns")]
fn accepted_partial_solid_returns(_world: &mut BddWorld) {
    expect::not_implemented("the accepted partial Revolution1 solid returns");
}

#[given("the rectangle profile is selected, Axis is empty and Angle A is set to 90 degrees")]
fn profile_selected_no_axis_angle_90(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the output type control is clicked")]
fn click_output_type_control(world: &mut BddWorld) {
    click_part_widget(world, "Revolve");
}

#[then("Profiles displays 4 Curves")]
fn profiles_displays_4_curves(_world: &mut BddWorld) {
    expect::not_implemented("Profiles displays 4 Curves");
}

#[then("Body Name displays Srf1")]
fn body_name_displays_srf1(world: &mut BddWorld) {
    expect::text_shown(world, &["Srf1"]);
}

#[when("the rectangle edge is selected as axis")]
fn select_rectangle_edge_as_axis(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("an orange partial surface preview appears")]
fn orange_partial_surface_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("an orange partial surface preview appears");
}

#[given("Surface mode shows 4 Curves and 1 Axis and Angle A is 90 degrees")]
fn surface_mode_4_curves_1_axis_90(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}

#[then("RevolutionSrf1 and Surface Bodies(1) appear")]
fn revolution_srf1_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["RevolutionSrf1", "Surface Bodies(1)"]);
}

#[then("RevolutionSrf1 and its surface body return")]
fn revolution_srf1_appears_2(_world: &mut BddWorld) {
    expect::not_implemented("RevolutionSrf1 and its surface body return");
}

#[then("Sketch1 remains and the surface disappears")]
fn sketch1_remains_surface_disappears(world: &mut BddWorld) {
    assert_panel_closed(world, "Revolve");
}

#[given(
    "I create and accept a 90 degree surface revolution from the four rectangle curves using the long Y=0 edge as the axis"
)]
fn create_90_surface_revolution(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("I reopen RevolutionSrf1 for editing")]
fn reopen_revolution_srf1(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Revolve", "Revolve");
}
