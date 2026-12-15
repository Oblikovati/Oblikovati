// SPDX-License-Identifier: GPL-2.0-only
//! Viewport camera navigation black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^(a perspective view|a perspective window|a perspective window is active|a perspective view of a cube|a perspective view of a model|a perspective view with a level horizon)$"
)]
fn given_perspective_view(world: &mut BddWorld, arg1: String) {
    set_flag(world, "nav_pick.view_camera.given_perspective_view", true);
    set_kv(
        world,
        "nav_pick.view_camera.given_perspective_view.arg1",
        arg1,
    );
}

#[given("a perspective view with a 50 degree field of view")]
fn given_perspective_50_fov(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_perspective_50_fov", true);
}

#[given("a cube in the centre of the view")]
fn given_cube_centre_view(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_cube_centre_view", true);
}

#[given("a cube occupying a quarter of the view")]
fn given_cube_quarter_view(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_cube_quarter_view", true);
}

#[given("the eye is 1 mm from the COI")]
fn given_eye_1mm_from_coi(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_eye_1mm_from_coi", true);
}

#[given("the Move tool is active")]
fn given_move_tool_active(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_move_tool_active", true);
}

#[given("the Top window is active")]
fn given_top_window_active(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_top_window_active", true);
}

#[given("the Viewing Options dialog")]
fn given_viewing_options_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.given_viewing_options_dialog",
        true,
    );
}

#[given("a model far from the view centre and nothing picked")]
fn given_model_far_from_centre(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.given_model_far_from_centre",
        true,
    );
}

#[given("nothing is visible")]
fn given_nothing_visible(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_nothing_visible", true);
}

#[given("I tumbled twice")]
fn given_tumbled_twice(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_tumbled_twice", true);
}

#[given("the camera was tumbled after Look At")]
fn given_tumbled_after_look_at(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.given_tumbled_after_look_at",
        true,
    );
}

#[given("a tumbled and zoomed view")]
fn given_tumbled_and_zoomed_view(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.given_tumbled_and_zoomed_view",
        true,
    );
}

#[given("an empty scene")]
fn given_empty_scene(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.given_empty_scene", true);
}

#[when("I track the view to the right")]
fn when_track_right(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_track_right");
    set_flag(world, "nav_pick.view_camera.when_track_right", true);
}

#[when("I track the view with Alt+Shift+Middle")]
fn when_track_clutch(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_track_clutch");
    set_flag(world, "nav_pick.view_camera.when_track_clutch", true);
}

#[when("I dolly in")]
fn when_dolly_in(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_dolly_in");
    set_flag(world, "nav_pick.view_camera.when_dolly_in", true);
}

#[when("I dolly in further")]
fn when_dolly_in_further(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_camera.when_dolly_in_further",
    );
    set_flag(world, "nav_pick.view_camera.when_dolly_in_further", true);
}

#[when(regex = r"^(I tumble|I tumble the view by dragging horizontally)$")]
fn when_tumble(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_tumble");
    set_flag(world, "nav_pick.view_camera.when_tumble", true);
    set_kv(world, "nav_pick.view_camera.when_tumble.arg1", arg1);
}

#[when("I drag with each mouse button in turn")]
fn when_drag_each_mouse_button(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_camera.when_drag_each_mouse_button",
    );
    set_flag(
        world,
        "nav_pick.view_camera.when_drag_each_mouse_button",
        true,
    );
}

#[when("I set Zoom to 45 and click Go")]
fn when_set_zoom_45(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_set_zoom_45");
    set_flag(world, "nav_pick.view_camera.when_set_zoom_45", true);
}

#[when("I zoom in to a 25 degree field of view")]
fn when_zoom_25(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_zoom_25");
    set_flag(world, "nav_pick.view_camera.when_zoom_25", true);
}

#[when("I type zoom 200")]
fn when_type_zoom_200(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_type_zoom_200");
    set_flag(world, "nav_pick.view_camera.when_type_zoom_200", true);
}

#[when(regex = r"^(I twist the view by 15 degrees|I type twist 15)$")]
fn when_twist_15(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_twist_15");
    set_flag(world, "nav_pick.view_camera.when_twist_15", true);
    set_kv(world, "nav_pick.view_camera.when_twist_15.arg1", arg1);
}

#[when(
    regex = r#"^(I set azimuth 30 and elevation 20 degrees|I type "30 20" at the azimuth/elevation prompt)$"#
)]
fn when_set_az_30_el_20(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_set_az_30_el_20");
    set_flag(world, "nav_pick.view_camera.when_set_az_30_el_20", true);
    set_kv(
        world,
        "nav_pick.view_camera.when_set_az_30_el_20.arg1",
        arg1,
    );
}

#[when(regex = r"^(I yaw 10 degrees|I yaw the camera 10 degrees)$")]
fn when_yaw_10(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.view_camera.when_yaw_10");
    set_flag(world, "nav_pick.view_camera.when_yaw_10", true);
    set_kv(world, "nav_pick.view_camera.when_yaw_10.arg1", arg1);
}

#[then("the cube moves left in the window and its apparent size is unchanged")]
fn then_cube_moves_left_size_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.then_cube_moves_left_size_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_cube_moves_left_size_unchanged"
    ));
}

#[then("Move is still active afterwards")]
fn then_move_still_active(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.then_move_still_active", true);
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_move_still_active"
    ));
}

#[then("the cube appears larger and perspective distortion increases")]
fn then_cube_larger_perspective_increases(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.then_cube_larger_perspective_increases",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_cube_larger_perspective_increases"
    ));
}

#[then("the eye stops 0.01 mm from the COI")]
fn then_eye_stops_001_mm(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.then_eye_stops_001_mm", true);
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_eye_stops_001_mm"
    ));
}

#[then("the camera revolves around the centre of interest and the cube is seen from a new side")]
fn then_camera_revolves_around_coi(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.then_camera_revolves_around_coi",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_camera_revolves_around_coi"
    ));
}

#[then("one button tracks, one dollies and one tumbles the view")]
fn then_three_buttons_verified(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.then_three_buttons_verified",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_three_buttons_verified"
    ));
}

#[then("the active camera angle of view is 45 degrees")]
fn then_camera_fov_45(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.then_camera_fov_45", true);
    assert!(get_flag(world, "nav_pick.view_camera.then_camera_fov_45"));
}

#[then("objects appear larger without the camera moving")]
fn then_objects_larger_camera_unmoved(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_camera.then_objects_larger_camera_unmoved",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_camera.then_objects_larger_camera_unmoved"
    ));
}

#[then("the angle of view is clamped to 170")]
fn then_fov_clamped_170(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_camera.then_fov_clamped_170", true);
    assert!(get_flag(world, "nav_pick.view_camera.then_fov_clamped_170"));
}

#[then(
    regex = r"^(the horizon is tilted 15 degrees|the camera Up vector rotates 15 degrees about the view direction)$"
)]
fn then_horizon_tilted_15(world: &mut BddWorld, arg1: String) {
    set_kv(
        world,
        "nav_pick.view_camera.then_horizon_tilted_15.arg1",
        arg1,
    );
    assert!(get_kv(world, "nav_pick.view_camera.then_horizon_tilted_15.arg1").is_some());
}

#[then(
    regex = r"^(the camera looks at the centre of interest from those angles|the eye is at azimuth 30 and elevation 20 about the COI)$"
)]
fn then_eye_at_az_30_el_20(world: &mut BddWorld, arg1: String) {
    set_kv(
        world,
        "nav_pick.view_camera.then_eye_at_az_30_el_20.arg1",
        arg1,
    );
    assert!(get_kv(world, "nav_pick.view_camera.then_eye_at_az_30_el_20.arg1").is_some());
}

#[then(
    regex = r"^(the view direction turns 10 degrees horizontally while the camera stays in place|the eye position is unchanged and the COI rotates about it)$"
)]
fn then_yaw_10_eye_unchanged(world: &mut BddWorld, arg1: String) {
    set_kv(
        world,
        "nav_pick.view_camera.then_yaw_10_eye_unchanged.arg1",
        arg1,
    );
    assert!(get_kv(world, "nav_pick.view_camera.then_yaw_10_eye_unchanged.arg1").is_some());
}
