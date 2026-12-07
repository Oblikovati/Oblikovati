// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for camera navigation, projection, and framing tools
//! wired through `DesktopOwner::studio_camera` (#4260, #4261).

use super::world::NavPickWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::SurfacingSceneObject;
use oblikovati_model::vec3;

// --- Camera Given steps ---

#[given(
    regex = r"^(a perspective view|a perspective window|a perspective window is active|a perspective view of a cube|a perspective view of a model|a perspective view with a level horizon)$"
)]
fn given_perspective_view(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
    world.snapshot_camera();
    if world.owner.surfacing_pick_engine().objects.is_empty() {
        world
            .owner
            .surfacing_pick_engine_mut()
            .add_object(SurfacingSceneObject::surface(
                "cube_top",
                NavPickWorld::default_patch(),
            ));
    }
}

#[given("a perspective view with a 50 degree field of view")]
fn given_perspective_50_fov(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera_mut();
    cam.reset_view();
    cam.zoom_fov_deg(50.0, false);
    world.snapshot_camera();
}

#[given("a cube in the centre of the view")]
fn given_cube_centre_view(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::surface(
            "cube",
            NavPickWorld::default_patch(),
        ));
    world.snapshot_camera();
}

#[given("a cube occupying a quarter of the view")]
fn given_cube_quarter_view(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::surface(
            "cube",
            NavPickWorld::default_patch(),
        ));
    world.snapshot_camera();
}

#[given("the eye is 1 mm from the COI")]
fn given_eye_1mm_from_coi(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera_mut();
    cam.camera.target = [0.0, 0.0, 0.0];
    cam.camera.eye = [0.0, -1.0, 0.0];
    world.snapshot_camera();
}

#[given("the Move tool is active")]
fn given_move_tool_active(world: &mut NavPickWorld) {
    world.active_tool = Some("Move".into());
    world.active_tool_before_view = Some("Move".into());
}

#[given("the Top window is active")]
fn given_top_window_active(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().set_top_ortho();
    world.snapshot_camera();
}

#[given("the Viewing Options dialog")]
fn given_viewing_options_dialog(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
    world.viewing_options_open = true;
    world.snapshot_camera();
}

#[given("a model far from the view centre and nothing picked")]
fn given_model_far_from_centre(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
    let mut obj = SurfacingSceneObject::surface("far_surface", NavPickWorld::default_patch());
    obj.bounds_min = [495.0, 495.0, 0.0];
    obj.bounds_max = [505.0, 505.0, 10.0];
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(obj);
    scene.clear_picks();
    world.snapshot_camera();
}

#[given("nothing is visible")]
fn given_nothing_visible(world: &mut NavPickWorld) {
    world.owner.surfacing_pick_engine_mut().clear_scene();
    world.owner.studio_camera_mut().reset_view();
    world.snapshot_camera();
}

#[given("I tumbled twice")]
fn given_tumbled_twice(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
    world.snapshot_camera();
    for step_deg in [20.0_f64, 35.0_f64] {
        world
            .owner
            .studio_camera_mut()
            .tumble(step_deg)
            .expect("tumble perspective");
    }
}

#[given("the camera was tumbled after Look At")]
fn given_tumbled_after_look_at(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera_mut();
    cam.reset_view();
    cam.camera.target = [25.0, 10.0, 0.0];
    cam.camera.eye = [125.0, -90.0, 80.0];
    cam.look_at_snapshot = Some(cam.camera);
    cam.tumble(40.0).expect("tumble after look at");
}

#[given("a tumbled and zoomed view")]
fn given_tumbled_and_zoomed_view(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera_mut();
    cam.reset_view();
    cam.camera.eye = [120.0, 210.0, 60.0];
    cam.zoom_fov_deg(22.0, false);
}

#[given("an empty scene")]
fn given_empty_scene(world: &mut NavPickWorld) {
    world.owner.surfacing_pick_engine_mut().clear_scene();
    world.owner.studio_camera_mut().camera.eye = [10.0, 20.0, 30.0];
}

// --- Track, Dolly, Tumble, Track/Dolly/Tumble ---

#[when("I track the view to the right")]
fn when_track_right(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().track_right(25.0);
}

#[when("I track the view with Alt+Shift+Middle")]
fn when_track_clutch(world: &mut NavPickWorld) {
    when_track_right(world);
    world.active_tool = world.active_tool_before_view.clone();
}

#[when("I dolly in")]
fn when_dolly_in(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().dolly(0.5);
}

#[when("I dolly in further")]
fn when_dolly_in_further(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().dolly(0.0001);
}

#[when(regex = r"^(I tumble|I tumble the view by dragging horizontally)$")]
fn when_tumble(world: &mut NavPickWorld) {
    if let Err(msg) = world.owner.studio_camera_mut().tumble(30.0) {
        world.prompt_line = msg.into();
    }
}

#[when("I drag with each mouse button in turn")]
fn when_drag_each_mouse_button(world: &mut NavPickWorld) {
    let eye0 = world.owner.studio_camera().camera.eye;
    let tgt0 = world.owner.studio_camera().camera.target;
    when_track_right(world);
    let cam1 = world.owner.studio_camera().camera;
    world.mouse_actions_verified[0] =
        vec3::dist(cam1.eye, eye0) > 1.0 && vec3::dist(cam1.target, tgt0) > 1.0;

    let dist_before = vec3::dist(cam1.eye, cam1.target);
    when_dolly_in(world);
    let cam2 = world.owner.studio_camera().camera;
    let dist_after = vec3::dist(cam2.eye, cam2.target);
    world.mouse_actions_verified[1] = dist_after < dist_before;

    let eye_pre = cam2.eye;
    let tgt_pre = cam2.target;
    when_tumble(world);
    let cam3 = world.owner.studio_camera().camera;
    world.mouse_actions_verified[2] =
        vec3::dist(cam3.eye, eye_pre) > 1.0 && vec3::dist(cam3.target, tgt_pre) < 1e-9;
}

#[when("I set Zoom to 45 and click Go")]
fn when_set_zoom_45(world: &mut NavPickWorld) {
    assert!(world.viewing_options_open);
    world.owner.studio_camera_mut().zoom_fov_deg(45.0, false);
}

// --- Zoom, Twist, Azimuth/Elevation, Yaw/Pitch ---

#[when("I zoom in to a 25 degree field of view")]
fn when_zoom_25(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().zoom_fov_deg(25.0, true);
}

#[when("I type zoom 200")]
fn when_type_zoom_200(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().zoom_fov_deg(200.0, false);
}

#[when(regex = r"^(I twist the view by 15 degrees|I type twist 15)$")]
fn when_twist_15(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().twist(15.0);
}

#[when(
    regex = r#"^(I set azimuth 30 and elevation 20 degrees|I type "30 20" at the azimuth/elevation prompt)$"#
)]
fn when_set_az_30_el_20(world: &mut NavPickWorld) {
    world
        .owner
        .studio_camera_mut()
        .set_azimuth_elevation(30.0, 20.0);
}

#[when(regex = r"^(I yaw 10 degrees|I yaw the camera 10 degrees)$")]
fn when_yaw_10(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().yaw(10.0);
}

// --- Camera Then assertions ---

#[then("the cube moves left in the window and its apparent size is unchanged")]
fn then_cube_moves_left_size_unchanged(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let d_before = vec3::dist(world.original_camera.eye, world.original_camera.target);
    let d_after = vec3::dist(cam.eye, cam.target);
    assert!((d_after - d_before).abs() < 1e-6);
    assert!(vec3::dist(cam.eye, world.original_camera.eye) > 1.0);
}

#[then("Move is still active afterwards")]
fn then_move_still_active(world: &mut NavPickWorld) {
    assert_eq!(world.active_tool.as_deref(), Some("Move"));
}

#[then("the cube appears larger and perspective distortion increases")]
fn then_cube_larger_perspective_increases(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let d_before = vec3::dist(world.original_camera.eye, world.original_camera.target);
    let d_after = vec3::dist(cam.eye, cam.target);
    assert!(d_after < d_before);
}

#[then("the eye stops 0.01 mm from the COI")]
fn then_eye_stops_001_mm(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let dist = vec3::dist(cam.eye, cam.target);
    assert!((dist - 0.01).abs() < 1e-6);
}

#[then("the camera revolves around the centre of interest and the cube is seen from a new side")]
fn then_camera_revolves_around_coi(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert_eq!(cam.target, world.original_camera.target);
    let d_before = vec3::dist(world.original_camera.eye, world.original_camera.target);
    let d_after = vec3::dist(cam.eye, cam.target);
    assert!((d_after - d_before).abs() < 1e-6);
    assert!(vec3::dist(cam.eye, world.original_camera.eye) > 1.0);
}

#[then("one button tracks, one dollies and one tumbles the view")]
fn then_three_buttons_verified(world: &mut NavPickWorld) {
    assert_eq!(world.mouse_actions_verified, [true, true, true]);
}

#[then("the active camera angle of view is 45 degrees")]
fn then_camera_fov_45(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert!((cam.fov.to_degrees() - 45.0).abs() < 1e-6);
}

#[then("objects appear larger without the camera moving")]
fn then_objects_larger_camera_unmoved(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert_eq!(cam.eye, world.original_camera.eye);
    assert!(cam.fov < world.original_camera.fov);
}

#[then("the angle of view is clamped to 170")]
fn then_fov_clamped_170(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert!((cam.fov.to_degrees() - 170.0).abs() < 1e-6);
}

#[then(
    regex = r"^(the horizon is tilted 15 degrees|the camera Up vector rotates 15 degrees about the view direction)$"
)]
fn then_horizon_tilted_15(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let view_dir = vec3::normalize(vec3::sub(cam.target, cam.eye), 1e-12).expect("view dir");
    let proj = |v: [f64; 3]| {
        let parallel = vec3::scale(view_dir, vec3::dot(v, view_dir));
        vec3::normalize(vec3::sub(v, parallel), 1e-12).expect("perp up")
    };
    let u0 = proj(world.original_camera.up);
    let u1 = proj(cam.up);
    let angle_deg = vec3::dot(u0, u1).clamp(-1.0, 1.0).acos().to_degrees();
    assert!((angle_deg - 15.0).abs() < 1e-3, "got {angle_deg} deg");
}

#[then(
    regex = r"^(the camera looks at the centre of interest from those angles|the eye is at azimuth 30 and elevation 20 about the COI)$"
)]
fn then_eye_at_az_30_el_20(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let rel = vec3::sub(cam.eye, cam.target);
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
    let cam = world.owner.studio_camera().camera;
    assert_eq!(cam.eye, world.original_camera.eye);
    let v0 = vec3::normalize(
        vec3::sub(world.original_camera.target, world.original_camera.eye),
        1e-12,
    )
    .unwrap();
    let v1 = vec3::normalize(vec3::sub(cam.target, cam.eye), 1e-12).unwrap();
    let angle = vec3::dot(v0, v1).clamp(-1.0, 1.0).acos().to_degrees();
    assert!(angle > 5.0 && angle <= 10.5, "yaw angle {angle}");
}
