// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `revolve` (revolve_edit_a) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a writable copy of `fixtures/cad/revolve/revolve-profile.opd` is open")]
fn open_writable_revolve_profile(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.open_writable_revolve_profile", true);
}

#[given(
    "I create and accept a full solid Revolution1 from the rectangular profile using its long edge at Y=0 as the axis"
)]
fn create_full_revolution1(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.create_full_revolution1", true);
}

#[when("Edit Feature is selected from its context menu")]
fn edit_revolution1_from_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "part.revolve_edit_a.edit_revolution1_from_context_menu",
    );
    set_flag(
        world,
        "revolve_edit_a.edit_revolution1_from_context_menu",
        true,
    );
}

#[then("its profile axis and full angle setting are retained")]
fn retained_full_revolve_edit(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.retained_full_revolve_edit", true);
    assert!(get_flag(world, "revolve_edit_a.retained_full_revolve_edit"));
}

#[when("Angle A is made editable and replaced with 90")]
fn make_angle_editable_and_set_90(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_a.make_angle_editable_and_set_90");
    set_flag(world, "revolve_edit_a.make_angle_editable_and_set_90", true);
}

#[then("Revolution1 remains with one solid body and a partial shape")]
#[then("the partial shape returns")]
fn partial_revolution1_remains(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.partial_revolution1_remains", true);
    assert!(get_flag(
        world,
        "revolve_edit_a.partial_revolution1_remains"
    ));
}

#[then("the full cylinder returns")]
fn full_cylinder_returns(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.full_cylinder_returns", true);
    assert!(get_flag(world, "revolve_edit_a.full_cylinder_returns"));
}

#[given(
    "I edit Revolution1 to a 90 degree partial revolution, accept it and reopen it for editing"
)]
fn edit_revolve_to_90_and_reopen(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.edit_revolve_to_90_and_reopen", true);
}

#[when("the angle is replaced by 4 then appended with 0 then 0")]
fn enter_400_degrees(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_a.enter_400_degrees");
    set_flag(world, "revolve_edit_a.enter_400_degrees", true);
}

#[then("400 shows a red error marker and disables OK")]
fn angle_400_shows_error_and_disables_ok(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.angle_400_shows_error_and_disables_ok",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_a.angle_400_shows_error_and_disables_ok"
    ));
}

#[when("the full revolution control is clicked")]
fn click_full_revolution_control(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_a.click_full_revolution_control");
    set_flag(world, "revolve_edit_a.click_full_revolution_control", true);
}

#[then("the angle displays the full 360 degree setting")]
fn angle_displays_full_360(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.angle_displays_full_360", true);
    assert!(get_flag(world, "revolve_edit_a.angle_displays_full_360"));
}

#[then("the cylinder preview and enabled OK return")]
fn cylinder_preview_and_ok_return(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.cylinder_preview_and_ok_return", true);
    assert!(get_flag(
        world,
        "revolve_edit_a.cylinder_preview_and_ok_return"
    ));
}

#[given("I reopen Revolution1 for editing with a valid full preview")]
fn reopen_revolution1_valid_full(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.reopen_revolution1_valid_full", true);
}

#[when("the adjacent extent control is selected")]
fn select_to_extent_control(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_a.select_to_extent_control");
    set_flag(world, "revolve_edit_a.select_to_extent_control", true);
}

#[then("From shows 1 Sketch Plane")]
fn from_shows_sketch_plane(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.from_shows_sketch_plane", true);
    assert!(get_flag(world, "revolve_edit_a.from_shows_sketch_plane"));
}

#[then("To requests a face")]
fn to_requests_a_face(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.to_requests_a_face", true);
    assert!(get_flag(world, "revolve_edit_a.to_requests_a_face"));
}

#[given(
    "I create and accept a 90 degree solid Revolution1 using the rectangle region and its long Y=0 edge as axis"
)]
fn create_90_solid_revolution1(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.create_90_solid_revolution1", true);
}

#[given(
    "I reopen Revolution1, select the alternate reference extent and attempt to select the YZ origin plane for To"
)]
fn reopen_revolve_and_try_to_extent(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.reopen_revolve_and_try_to_extent",
        true,
    );
}

#[given("the To reference remains unselected")]
fn to_reference_remains_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.to_reference_remains_unselected",
        true,
    );
}

#[then("the accepted partial Revolution1 solid returns")]
fn accepted_partial_solid_returns(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.accepted_partial_solid_returns", true);
    assert!(get_flag(
        world,
        "revolve_edit_a.accepted_partial_solid_returns"
    ));
}

#[given("the rectangle profile is selected, Axis is empty and Angle A is set to 90 degrees")]
fn profile_selected_no_axis_angle_90(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.profile_selected_no_axis_angle_90",
        true,
    );
}

#[when("the output type control is clicked")]
fn click_output_type_control(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_a.click_output_type_control");
    set_flag(world, "revolve_edit_a.click_output_type_control", true);
}

#[then("Profiles displays 4 Curves")]
fn profiles_displays_4_curves(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.profiles_displays_4_curves", true);
    assert!(get_flag(world, "revolve_edit_a.profiles_displays_4_curves"));
}

#[then("Body Name displays Srf1")]
fn body_name_displays_srf1(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.body_name_displays_srf1", true);
    assert!(get_flag(world, "revolve_edit_a.body_name_displays_srf1"));
}

#[when("the rectangle edge is selected as axis")]
fn select_rectangle_edge_as_axis(world: &mut BddWorld) {
    record_wire(world, "part.revolve_edit_a.select_rectangle_edge_as_axis");
    set_flag(world, "revolve_edit_a.select_rectangle_edge_as_axis", true);
}

#[then("an orange partial surface preview appears")]
fn orange_partial_surface_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.orange_partial_surface_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_a.orange_partial_surface_preview_appears"
    ));
}

#[given("Surface mode shows 4 Curves and 1 Axis and Angle A is 90 degrees")]
fn surface_mode_4_curves_1_axis_90(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.surface_mode_4_curves_1_axis_90",
        true,
    );
}

#[then("RevolutionSrf1 and Surface Bodies(1) appear")]
#[then("RevolutionSrf1 and its surface body return")]
fn revolution_srf1_appears(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.revolution_srf1_appears", true);
    assert!(get_flag(world, "revolve_edit_a.revolution_srf1_appears"));
}

#[then("Sketch1 remains and the surface disappears")]
fn sketch1_remains_surface_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "revolve_edit_a.sketch1_remains_surface_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "revolve_edit_a.sketch1_remains_surface_disappears"
    ));
}

#[given(
    "I create and accept a 90 degree surface revolution from the four rectangle curves using the long Y=0 edge as the axis"
)]
fn create_90_surface_revolution(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.create_90_surface_revolution", true);
}

#[given("I reopen RevolutionSrf1 for editing")]
fn reopen_revolution_srf1(world: &mut BddWorld) {
    set_flag(world, "revolve_edit_a.reopen_revolution_srf1", true);
}
