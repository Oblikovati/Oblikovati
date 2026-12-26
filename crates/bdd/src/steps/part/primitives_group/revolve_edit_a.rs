// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_edit_a) Cucumber steps (#4305, #4425).

use super::revolve_core::{
    ANGLE, DIRECTION, SOLID, SURFACE, accept, angle_refused, cylinder_share, open_with_angle,
    reopen, select_axis,
};
use crate::{
    steps::{
        expect,
        part::{panel, preview_view, shared::open_part_fixture},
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
    open_with_angle(world, "360 deg");
    accept(world, SOLID);
    cylinder_share(world, 1.0);
}

#[when("Edit Feature is selected from its context menu")]
fn edit_revolution1_from_context_menu(world: &mut BddWorld) {
    let row = panel::feature_row(world, SOLID);
    world.right_click_at(row).expect("right-click the row");
    panel::press(world, "Edit Feature", "list item");
}

#[then("its profile axis and full angle setting are retained")]
fn retained_full_revolve_edit(world: &mut BddWorld) {
    panel::field_holds(world, "Profile", "1/1");
    panel::field_holds(world, "Axis", "1/1");
    panel::field_holds(world, ANGLE, "360 deg");
}

#[when("Angle A is made editable and replaced with 90")]
fn make_angle_editable_and_set_90(world: &mut BddWorld) {
    panel::enter(world, ANGLE, "90");
}

#[then("Revolution1 remains with one solid body and a partial shape")]
#[then("the partial shape returns")]
fn partial_revolution1_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    cylinder_share(world, 0.25);
}

#[then("the full cylinder returns")]
fn full_cylinder_returns(world: &mut BddWorld) {
    cylinder_share(world, 1.0);
}

#[given(
    "I edit Revolution1 to a 90 degree partial revolution, accept it and reopen it for editing"
)]
fn edit_revolve_to_90_and_reopen(world: &mut BddWorld) {
    reopen(world, SOLID);
    panel::enter(world, ANGLE, "90 deg");
    accept(world, SOLID);
    cylinder_share(world, 0.25);
    reopen(world, SOLID);
}

#[when("the angle is replaced by 4 then appended with 0 then 0")]
fn enter_400_degrees(world: &mut BddWorld) {
    panel::enter(world, ANGLE, "400");
}

#[then("400 shows a red error marker and disables OK")]
fn angle_400_shows_error_and_disables_ok(world: &mut BddWorld) {
    angle_refused(world);
}

#[when("the full revolution control is clicked")]
fn click_full_revolution_control(world: &mut BddWorld) {
    panel::press(world, "Full Turn", "button");
}

#[then("the angle displays the full 360 degree setting")]
fn angle_displays_full_360(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "360 deg");
}

#[then("the cylinder preview and enabled OK return")]
fn cylinder_preview_and_ok_return(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[given("I reopen Revolution1 for editing with a valid full preview")]
fn reopen_revolution1_valid_full(world: &mut BddWorld) {
    reopen(world, SOLID);
    panel::field_holds(world, ANGLE, "360 deg");
    preview_view::shown_on_a_side(world);
}

#[when("the adjacent extent control is selected")]
fn select_to_extent_control(world: &mut BddWorld) {
    panel::choose(world, "Extent", "To");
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
    open_with_angle(world, "90 deg");
    accept(world, SOLID);
    cylinder_share(world, 0.25);
}

#[given(
    "I reopen Revolution1, select the alternate reference extent and attempt to select the YZ origin plane for To"
)]
fn reopen_revolve_and_try_to_extent(world: &mut BddWorld) {
    reopen(world, SOLID);
    select_to_extent_control(world);
    panel::press(world, "To", "button");
    panel::press(world, "YZ Plane", "tree item");
}

#[given("the To reference remains unselected")]
fn to_reference_remains_unselected(world: &mut BddWorld) {
    expect::field_value(world, "To", "0/1");
}

#[then("the accepted partial Revolution1 solid returns")]
fn accepted_partial_solid_returns(world: &mut BddWorld) {
    cylinder_share(world, 0.25);
}

#[given("the rectangle profile is selected, Axis is empty and Angle A is set to 90 degrees")]
fn profile_selected_no_axis_angle_90(world: &mut BddWorld) {
    expect::field_value(world, "Axis", "0/1");
    panel::enter(world, ANGLE, "90 deg");
}

#[when("the output type control is clicked")]
fn click_output_type_control(world: &mut BddWorld) {
    panel::press(world, "Surface Output", "check box");
    expect::widget_checked(world, &["Surface Output"], true);
}

#[then("Profiles displays 4 Curves")]
fn profiles_displays_4_curves(_world: &mut BddWorld) {
    expect::not_implemented("Profiles displays 4 Curves");
}

#[then("Body Name displays Srf1")]
fn body_name_displays_srf1(world: &mut BddWorld) {
    expect::field_value(world, "Body Name", "Srf1");
}

#[when("the rectangle edge is selected as axis")]
fn select_rectangle_edge_as_axis(world: &mut BddWorld) {
    select_axis(world);
}

#[then("an orange partial surface preview appears")]
fn orange_partial_surface_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("an orange partial surface preview appears");
}

#[given("Surface mode shows 4 Curves and 1 Axis and Angle A is 90 degrees")]
fn surface_mode_4_curves_1_axis_90(world: &mut BddWorld) {
    select_axis(world);
    panel::enter(world, ANGLE, "90 deg");
    click_output_type_control(world);
}

#[then("RevolutionSrf1 and Surface Bodies(1) appear")]
#[then("RevolutionSrf1 and its surface body return")]
fn revolution_srf1_appears(world: &mut BddWorld) {
    expect::browser_rows(world, &[SURFACE, "Surface Bodies(1)"], true);
}

#[then("Sketch1 remains and the surface disappears")]
fn sketch1_remains_surface_disappears(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
    expect::browser_rows(world, &[SURFACE, "Surface Bodies(1)"], false);
}

#[given(
    "I create and accept a 90 degree surface revolution from the four rectangle curves using the long Y=0 edge as the axis"
)]
fn create_90_surface_revolution(world: &mut BddWorld) {
    open_with_angle(world, "90 deg");
    click_output_type_control(world);
    accept(world, SURFACE);
    revolution_srf1_appears(world);
}

#[given("I reopen RevolutionSrf1 for editing")]
fn reopen_revolution_srf1(world: &mut BddWorld) {
    reopen(world, SURFACE);
    panel::field_holds(world, DIRECTION, "Default");
}
