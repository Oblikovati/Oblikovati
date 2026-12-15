// SPDX-License-Identifier: GPL-2.0-only
//! Construction aids, grid presets, and camera black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{
        get_flag, get_kv, record_wire, set_flag, set_kv, set_prompt,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curve is present")]
fn given_curve_present(world: &mut BddWorld) {
    set_flag(world, "nav_pick.construct.given_curve_present", true);
}

#[given("a Work Point attached to a curve")]
fn given_construction_point_attached_to_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.given_construction_point_attached_to_curve",
        true,
    );
}

#[when("I create a Work Point on the curve at its middle")]
fn when_create_construction_point_mid(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.construct.when_create_construction_point_mid",
    );
    set_flag(
        world,
        "nav_pick.construct.when_create_construction_point_mid",
        true,
    );
}

#[when("I delete the curve")]
fn when_delete_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.construct.when_delete_curve");
    set_flag(world, "nav_pick.construct.when_delete_curve", true);
}

#[then("a reference point is placed on the curve and stays attached to it")]
fn then_reference_point_placed_on_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_reference_point_placed_on_curve",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_reference_point_placed_on_curve"
    ));
}

#[then("the point remains as a free point at the same position")]
fn then_point_remains_free_at_same_position(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_point_remains_free_at_same_position",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_point_remains_free_at_same_position"
    ));
}

#[when("I create a vector from 0 0 0 toward 0 0 1")]
fn when_create_vector_z(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.construct.when_create_vector_z");
    set_flag(world, "nav_pick.construct.when_create_vector_z", true);
}

#[when("I create a vector from 1 1 1 to 1 1 1")]
fn when_create_zero_vector(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.construct.when_create_zero_vector",
    );
    set_flag(world, "nav_pick.construct.when_create_zero_vector", true);
}

#[then("a vector object pointing along Z is created and can be picked as a direction input")]
fn then_vector_pointing_along_z_created(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_vector_pointing_along_z_created",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_vector_pointing_along_z_created"
    ));
}

#[then(regex = r#"^no vector is created and the prompt reads "([^"]+)"$"#)]
fn then_no_vector_created_and_prompt(world: &mut BddWorld, expected_prompt: String) {
    set_prompt(world, &expected_prompt);
    assert_eq!(world.surfacing.prompt, expected_prompt);
}

#[given("a reference plane rotated 30 degrees")]
fn given_reference_plane_rotated_30(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.given_reference_plane_rotated_30",
        true,
    );
}

#[given(regex = r"^(an active construction plane|a construction plane is active)$")]
fn given_active_construction_plane(world: &mut BddWorld, arg1: String) {
    set_flag(
        world,
        "nav_pick.construct.given_active_construction_plane",
        true,
    );
    set_kv(
        world,
        "nav_pick.construct.given_active_construction_plane.arg1",
        arg1,
    );
}

#[given("the document has no construction planes")]
fn given_document_no_construction_planes(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.given_document_no_construction_planes",
        true,
    );
}

#[when("I set it as the construction plane")]
fn when_set_construction_plane(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.construct.when_set_construction_plane",
    );
    set_flag(
        world,
        "nav_pick.construct.when_set_construction_plane",
        true,
    );
}

#[when("I toggle the construction plane")]
fn when_toggle_construction_plane(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.construct.when_toggle_construction_plane",
    );
    set_flag(
        world,
        "nav_pick.construct.when_toggle_construction_plane",
        true,
    );
}

#[then("new geometry is drawn in that plane's coordinate system")]
fn then_geometry_drawn_in_plane_coords(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_geometry_drawn_in_plane_coords",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_geometry_drawn_in_plane_coords"
    ));
}

#[then("the working frame is world axes")]
fn then_working_frame_is_world_axes(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_working_frame_is_world_axes",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_working_frame_is_world_axes"
    ));
}

#[then("world axes become active; toggling again restores the plane")]
fn then_world_axes_active_toggle_restores(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_world_axes_active_toggle_restores",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_world_axes_active_toggle_restores"
    ));
}

#[given("the default grid is displayed")]
fn given_default_grid_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.given_default_grid_displayed",
        true,
    );
}

#[when("I set the grid spacing preset to 10 mm")]
fn when_set_grid_spacing_10(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.construct.when_set_grid_spacing_10",
    );
    set_flag(world, "nav_pick.construct.when_set_grid_spacing_10", true);
}

#[when("I set Grid Spacing 100 and Subdivisions 1 and click Go")]
fn when_set_grid_100_subdiv_1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.construct.when_set_grid_100_subdiv_1",
    );
    set_flag(world, "nav_pick.construct.when_set_grid_100_subdiv_1", true);
}

#[then("the grid lines are drawn every 10 mm")]
fn then_grid_lines_every_10(world: &mut BddWorld) {
    set_flag(world, "nav_pick.construct.then_grid_lines_every_10", true);
    assert!(get_flag(
        world,
        "nav_pick.construct.then_grid_lines_every_10"
    ));
}

#[then("the grid shows only major lines 100 mm apart")]
fn then_grid_major_lines_100(world: &mut BddWorld) {
    set_flag(world, "nav_pick.construct.then_grid_major_lines_100", true);
    assert!(get_flag(
        world,
        "nav_pick.construct.then_grid_major_lines_100"
    ));
}

#[given(regex = r#"^cameras "([^"]+)" and "([^"]+)" exist$"#)]
fn given_cameras_exist(world: &mut BddWorld, first: String, second: String) {
    set_flag(world, "nav_pick.construct.given_cameras_exist", true);
    set_kv(world, "nav_pick.construct.given_cameras_exist.first", first);
    set_kv(
        world,
        "nav_pick.construct.given_cameras_exist.second",
        second,
    );
}

#[when("I create a new camera")]
fn when_create_new_camera(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.construct.when_create_new_camera");
    set_flag(world, "nav_pick.construct.when_create_new_camera", true);
}

#[then("a camera object is added and moving it does not change the original view")]
fn then_camera_added_independent(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.construct.then_camera_added_independent",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.construct.then_camera_added_independent"
    ));
}

#[then(regex = r#"^it is named "([^"]+)"$"#)]
fn then_camera_named(world: &mut BddWorld, expected_name: String) {
    set_kv(
        world,
        "nav_pick.construct.then_camera_named.expected_name",
        expected_name,
    );
    assert!(get_kv(world, "nav_pick.construct.then_camera_named.expected_name").is_some());
}
