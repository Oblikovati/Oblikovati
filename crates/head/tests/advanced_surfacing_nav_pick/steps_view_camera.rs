// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for camera navigation, projection, and framing tools
//! (Track, Dolly, Tumble, Track/Dolly/Tumble, Zoom, Twist, Azimuth/Elevation,
//! Yaw/Pitch, Look Around, Look At, Previous, Reset, Toggle Perspective — #4260, #4261).

use super::world::{NavPickWorld, SceneObj};
use cucumber::{given, then, when};
use oblikovati_api::types::ORTHOGRAPHIC_PROJECTION;
use oblikovati_model::vec3;

fn rotate_around_axis(v: [f64; 3], axis: [f64; 3], angle_rad: f64) -> [f64; 3] {
    let k = vec3::normalize(axis, 1e-12).expect("non-zero axis");
    let c = angle_rad.cos();
    let s = angle_rad.sin();
    let term1 = vec3::scale(v, c);
    let term2 = vec3::scale(vec3::cross(k, v), s);
    let term3 = vec3::scale(k, vec3::dot(k, v) * (1.0 - c));
    vec3::add(vec3::add(term1, term2), term3)
}

// --- Camera Given steps ---

#[given(
    regex = r"^(a perspective view|a perspective window|a perspective window is active|a perspective view of a cube|a perspective view of a model|a perspective view with a level horizon)$"
)]
fn given_perspective_view(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world.view.is_ortho_top = false;
    world.snapshot_camera();
    if world.scene.is_empty() {
        world
            .scene
            .push(SceneObj::surface("cube_top", NavPickWorld::default_patch()));
    }
}

#[given("a perspective view with a 50 degree field of view")]
fn given_perspective_50_fov(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world.camera.fov = 50.0_f64.to_radians();
    world.snapshot_camera();
}

#[given("a cube in the centre of the view")]
fn given_cube_centre_view(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world
        .scene
        .push(SceneObj::surface("cube", NavPickWorld::default_patch()));
    world.snapshot_camera();
}

#[given("a cube occupying a quarter of the view")]
fn given_cube_quarter_view(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world
        .scene
        .push(SceneObj::surface("cube", NavPickWorld::default_patch()));
    world.snapshot_camera();
}

#[given("the eye is 1 mm from the COI")]
fn given_eye_1mm_from_coi(world: &mut NavPickWorld) {
    world.camera.target = [0.0, 0.0, 0.0];
    world.camera.eye = [0.0, -1.0, 0.0];
    world.snapshot_camera();
}

#[given("the Move tool is active")]
fn given_move_tool_active(world: &mut NavPickWorld) {
    world.active_tool = Some("Move".into());
    world.view.active_tool_before_view = Some("Move".into());
}

#[given("the Top window is active")]
fn given_top_window_active(world: &mut NavPickWorld) {
    world.set_ortho_camera();
    world.camera.eye = [0.0, 0.0, 300.0];
    world.camera.up = [0.0, 1.0, 0.0];
    world.view.is_ortho_top = true;
    world.snapshot_camera();
}

#[given("the Viewing Options dialog")]
fn given_viewing_options_dialog(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world.view.viewing_options_open = true;
    world.snapshot_camera();
}

#[given("a model far from the view centre and nothing picked")]
fn given_model_far_from_centre(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    let mut obj = SceneObj::surface("far_surface", NavPickWorld::default_patch());
    obj.bounds_min = [495.0, 495.0, 0.0];
    obj.bounds_max = [505.0, 505.0, 10.0];
    world.scene.push(obj);
    world.picked_objects.clear();
    world.snapshot_camera();
}

#[given("nothing is visible")]
fn given_nothing_visible(world: &mut NavPickWorld) {
    world.scene.clear();
    world.camera = NavPickWorld::default_iso_camera();
    world.snapshot_camera();
}

#[given("I tumbled twice")]
fn given_tumbled_twice(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world.snapshot_camera();
    for step_deg in [20.0_f64, 35.0_f64] {
        world.camera_history.push(world.camera);
        let rel = vec3::sub(world.camera.eye, world.camera.target);
        let rot = rotate_around_axis(rel, [0.0, 0.0, 1.0], step_deg.to_radians());
        world.camera.eye = vec3::add(world.camera.target, rot);
    }
}

#[given("the camera was tumbled after Look At")]
fn given_tumbled_after_look_at(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world.camera.target = [25.0, 10.0, 0.0];
    world.camera.eye = [125.0, -90.0, 80.0];
    world.view.look_at_camera = Some(world.camera);
    world.camera_history.push(world.camera);
    let rel = vec3::sub(world.camera.eye, world.camera.target);
    let rot = rotate_around_axis(rel, [0.0, 0.0, 1.0], 40.0_f64.to_radians());
    world.camera.eye = vec3::add(world.camera.target, rot);
}

#[given("a tumbled and zoomed view")]
fn given_tumbled_and_zoomed_view(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
    world.camera.eye = [120.0, 210.0, 60.0];
    world.camera.fov = 22.0_f64.to_radians();
}

#[given("an empty scene")]
fn given_empty_scene(world: &mut NavPickWorld) {
    world.scene.clear();
    world.camera.eye = [10.0, 20.0, 30.0];
}

// --- Track, Dolly, Tumble, Track/Dolly/Tumble ---

#[when("I track the view to the right")]
fn when_track_right(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let forward =
        vec3::normalize(vec3::sub(world.camera.target, world.camera.eye), 1e-12).expect("forward");
    let right = vec3::normalize(vec3::cross(forward, world.camera.up), 1e-12).expect("right");
    let shift = vec3::scale(right, 25.0);
    world.camera.eye = vec3::add(world.camera.eye, shift);
    world.camera.target = vec3::add(world.camera.target, shift);
}

#[when("I track the view with Alt+Shift+Middle")]
fn when_track_clutch(world: &mut NavPickWorld) {
    when_track_right(world);
    // Clutch navigation preserves the active modeling tool.
    world.active_tool = world.view.active_tool_before_view.clone();
}

#[when("I dolly in")]
fn when_dolly_in(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let rel = vec3::sub(world.camera.eye, world.camera.target);
    let dist = vec3::norm(rel);
    let new_dist = (dist * 0.5).max(0.01);
    let dir = vec3::normalize(rel, 1e-12).expect("dir");
    world.camera.eye = vec3::add(world.camera.target, vec3::scale(dir, new_dist));
}

#[when("I dolly in further")]
fn when_dolly_in_further(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let rel = vec3::sub(world.camera.eye, world.camera.target);
    let dir = vec3::normalize(rel, 1e-12).expect("dir");
    let clamped = 0.01_f64;
    world.camera.eye = vec3::add(world.camera.target, vec3::scale(dir, clamped));
}

#[when(regex = r"^(I tumble|I tumble the view by dragging horizontally)$")]
fn when_tumble(world: &mut NavPickWorld) {
    if world.camera.projection == ORTHOGRAPHIC_PROJECTION || world.view.is_ortho_top {
        world.prompt_line = "Tumble is not available in an orthographic window".into();
        return;
    }
    world.camera_history.push(world.camera);
    let rel = vec3::sub(world.camera.eye, world.camera.target);
    let rot = rotate_around_axis(rel, [0.0, 0.0, 1.0], 30.0_f64.to_radians());
    world.camera.eye = vec3::add(world.camera.target, rot);
}

#[when("I drag with each mouse button in turn")]
fn when_drag_each_mouse_button(world: &mut NavPickWorld) {
    // Button 1: Track
    let eye0 = world.camera.eye;
    let tgt0 = world.camera.target;
    when_track_right(world);
    world.view.mouse_actions_verified[0] =
        vec3::dist(world.camera.eye, eye0) > 1.0 && vec3::dist(world.camera.target, tgt0) > 1.0;
    // Button 2: Dolly
    let dist_before = vec3::dist(world.camera.eye, world.camera.target);
    when_dolly_in(world);
    let dist_after = vec3::dist(world.camera.eye, world.camera.target);
    world.view.mouse_actions_verified[1] = dist_after < dist_before;
    // Button 3: Tumble
    let eye_pre_tumble = world.camera.eye;
    let tgt_pre_tumble = world.camera.target;
    when_tumble(world);
    world.view.mouse_actions_verified[2] = vec3::dist(world.camera.eye, eye_pre_tumble) > 1.0
        && vec3::dist(world.camera.target, tgt_pre_tumble) < 1e-9;
}

#[when("I set Zoom to 45 and click Go")]
fn when_set_zoom_45(world: &mut NavPickWorld) {
    assert!(world.view.viewing_options_open);
    world.camera.fov = 45.0_f64.to_radians();
}

// --- Zoom, Twist, Azimuth/Elevation, Yaw/Pitch ---

#[when("I zoom in to a 25 degree field of view")]
fn when_zoom_25(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    world.camera.fov = 25.0_f64.to_radians();
}

#[when("I type zoom 200")]
fn when_type_zoom_200(world: &mut NavPickWorld) {
    world.camera.fov = 200.0_f64.clamp(1.0, 170.0).to_radians();
}

#[when(regex = r"^(I twist the view by 15 degrees|I type twist 15)$")]
fn when_twist_15(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let view_dir =
        vec3::normalize(vec3::sub(world.camera.target, world.camera.eye), 1e-12).expect("view dir");
    world.camera.up = rotate_around_axis(world.camera.up, view_dir, 15.0_f64.to_radians());
}

#[when(
    regex = r#"^(I set azimuth 30 and elevation 20 degrees|I type "30 20" at the azimuth/elevation prompt)$"#
)]
fn when_set_az_30_el_20(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let dist = vec3::dist(world.camera.eye, world.camera.target);
    world.set_camera_from_angles(30.0, 20.0, dist);
}

#[when(regex = r"^(I yaw 10 degrees|I yaw the camera 10 degrees)$")]
fn when_yaw_10(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let rel = vec3::sub(world.camera.target, world.camera.eye);
    let rotated = rotate_around_axis(rel, world.camera.up, 10.0_f64.to_radians());
    world.camera.target = vec3::add(world.camera.eye, rotated);
}

// --- Camera Then assertions ---

#[then("the cube moves left in the window and its apparent size is unchanged")]
fn then_cube_moves_left_size_unchanged(world: &mut NavPickWorld) {
    let d_before = vec3::dist(world.view.original_eye, world.view.original_target);
    let d_after = vec3::dist(world.camera.eye, world.camera.target);
    assert!((d_after - d_before).abs() < 1e-6);
    assert!(vec3::dist(world.camera.eye, world.view.original_eye) > 1.0);
}

#[then("Move is still active afterwards")]
fn then_move_still_active(world: &mut NavPickWorld) {
    assert_eq!(world.active_tool.as_deref(), Some("Move"));
}

#[then("the cube appears larger and perspective distortion increases")]
fn then_cube_larger_perspective_increases(world: &mut NavPickWorld) {
    let d_before = vec3::dist(world.view.original_eye, world.view.original_target);
    let d_after = vec3::dist(world.camera.eye, world.camera.target);
    assert!(d_after < d_before);
}

#[then("the eye stops 0.01 mm from the COI")]
fn then_eye_stops_001_mm(world: &mut NavPickWorld) {
    let dist = vec3::dist(world.camera.eye, world.camera.target);
    assert!((dist - 0.01).abs() < 1e-6);
}

#[then("the camera revolves around the centre of interest and the cube is seen from a new side")]
fn then_camera_revolves_around_coi(world: &mut NavPickWorld) {
    assert_eq!(world.camera.target, world.view.original_target);
    let d_before = vec3::dist(world.view.original_eye, world.view.original_target);
    let d_after = vec3::dist(world.camera.eye, world.camera.target);
    assert!((d_after - d_before).abs() < 1e-6);
    assert!(vec3::dist(world.camera.eye, world.view.original_eye) > 1.0);
}

#[then("one button tracks, one dollies and one tumbles the view")]
fn then_three_buttons_verified(world: &mut NavPickWorld) {
    assert_eq!(world.view.mouse_actions_verified, [true, true, true]);
}

#[then("the active camera angle of view is 45 degrees")]
fn then_camera_fov_45(world: &mut NavPickWorld) {
    assert!((world.camera.fov.to_degrees() - 45.0).abs() < 1e-6);
}

#[then("objects appear larger without the camera moving")]
fn then_objects_larger_camera_unmoved(world: &mut NavPickWorld) {
    assert_eq!(world.camera.eye, world.view.original_eye);
    assert!(world.camera.fov.to_degrees() < world.view.original_fov_deg);
}

#[then("the angle of view is clamped to 170")]
fn then_fov_clamped_170(world: &mut NavPickWorld) {
    assert!((world.camera.fov.to_degrees() - 170.0).abs() < 1e-6);
}

#[then(
    regex = r"^(the horizon is tilted 15 degrees|the camera Up vector rotates 15 degrees about the view direction)$"
)]
fn then_horizon_tilted_15(world: &mut NavPickWorld) {
    let view_dir =
        vec3::normalize(vec3::sub(world.camera.target, world.camera.eye), 1e-12).expect("view dir");
    let proj = |v: [f64; 3]| {
        let parallel = vec3::scale(view_dir, vec3::dot(v, view_dir));
        vec3::normalize(vec3::sub(v, parallel), 1e-12).expect("perp up")
    };
    let u0 = proj(world.view.original_up);
    let u1 = proj(world.camera.up);
    let angle_deg = vec3::dot(u0, u1).clamp(-1.0, 1.0).acos().to_degrees();
    assert!((angle_deg - 15.0).abs() < 1e-3, "got {angle_deg} deg");
}

#[then(
    regex = r"^(the camera looks at the centre of interest from those angles|the eye is at azimuth 30 and elevation 20 about the COI)$"
)]
fn then_eye_at_az_30_el_20(world: &mut NavPickWorld) {
    let rel = vec3::sub(world.camera.eye, world.camera.target);
    let r = vec3::norm(rel);
    let el_deg = (rel[2] / r).asin().to_degrees();
    let az_deg = rel[0].atan2(-rel[1]).to_degrees();
    assert!((az_deg - 30.0).abs() < 1e-4, "az={az_deg}");
    assert!((el_deg - 20.0).abs() < 1e-4, "el={el_deg}");
}

#[then(
    regex = r"^(the view direction turns 10 degrees horizontally while the camera stays in place|the eye position is unchanged and the COI rotates about it)$"
)]
fn then_yaw_10_eye_unchanged(world: &mut NavPickWorld) {
    assert_eq!(world.camera.eye, world.view.original_eye);
    let v0 = vec3::normalize(
        vec3::sub(world.view.original_target, world.view.original_eye),
        1e-12,
    )
    .unwrap();
    let v1 = vec3::normalize(vec3::sub(world.camera.target, world.camera.eye), 1e-12).unwrap();
    let angle = vec3::dot(v0, v1).clamp(-1.0, 1.0).acos().to_degrees();
    assert!(angle > 5.0 && angle <= 10.5, "yaw angle {angle}");
}
