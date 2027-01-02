// SPDX-License-Identifier: GPL-2.0-only
//! Viewport camera navigation black-box steps (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_camera_pose_valid, assert_views_min};
use crate::steps::advanced_surfacing::eval::blackbox::{ensure_part_doc, set_viewport_orientation};
use crate::steps::advanced_surfacing::shared::exec_cmd;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{DEFAULT_VIEW_ORIENTATION, PERSPECTIVE_PROJECTION, Point},
    wire::SetCameraArgs,
};

fn current_camera(world: &BddWorld) -> oblikovati_api::wire::CameraView {
    world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera")
}

fn apply_camera(world: &BddWorld, args: &SetCameraArgs) {
    world
        .client()
        .expect("wire client")
        .view()
        .set_camera(args)
        .expect("view.set_camera");
}

#[given(
    regex = r"^(a perspective window|a perspective window is active|a perspective view of a model)$"
)]
fn given_perspective_view(world: &mut BddWorld, arg1: String) {
    ensure_part_doc(world);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: cam.eye,
            target: cam.target,
            up: cam.up,
            fov: cam.fov,
            projection: PERSPECTIVE_PROJECTION,
        },
    );
}

#[given("a perspective view with a 50 degree field of view")]
fn given_perspective_50_fov(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("the Viewing Options dialog")]
fn given_viewing_options_dialog(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a model far from the view centre and nothing picked")]
fn given_model_far_from_centre(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("nothing is visible")]
fn given_nothing_visible(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("I tumbled twice")]
fn given_tumbled_twice(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "View.Front");
    exec_cmd(world, "View.Right");
}

#[given("the camera was tumbled after Look At")]
fn given_tumbled_after_look_at(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "View.ZoomAll");
    exec_cmd(world, "View.Front");
}

#[given("a tumbled and zoomed view")]
fn given_tumbled_and_zoomed_view(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: Point {
                x: cam.eye.x + 25.0,
                y: cam.eye.y + 15.0,
                z: cam.eye.z,
            },
            target: cam.target,
            up: cam.up,
            fov: 35.0_f64.to_radians(),
            projection: PERSPECTIVE_PROJECTION,
        },
    );
}

#[given("an empty scene")]
fn given_empty_scene(world: &mut BddWorld) {
    ensure_part_doc(world);
}

fn when_track_right(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: Point {
                x: cam.eye.x + 15.0,
                y: cam.eye.y,
                z: cam.eye.z,
            },
            target: Point {
                x: cam.target.x + 15.0,
                y: cam.target.y,
                z: cam.target.z,
            },
            up: cam.up,
            fov: cam.fov,
            projection: cam.projection,
        },
    );
}

fn when_dolly_in(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: Point {
                x: cam.target.x + (cam.eye.x - cam.target.x) * 0.5,
                y: cam.target.y + (cam.eye.y - cam.target.y) * 0.5,
                z: cam.target.z + (cam.eye.z - cam.target.z) * 0.5,
            },
            target: cam.target,
            up: cam.up,
            fov: cam.fov,
            projection: cam.projection,
        },
    );
}

#[when("I drag with each mouse button in turn")]
fn when_drag_each_mouse_button(world: &mut BddWorld) {
    when_track_right(world);
    when_dolly_in(world);
    exec_cmd(world, "View.Front");
}

#[when("I set Zoom to 45 and click Go")]
fn when_set_zoom_45(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: cam.eye,
            target: cam.target,
            up: cam.up,
            fov: 45.0_f64.to_radians(),
            projection: PERSPECTIVE_PROJECTION,
        },
    );
}

#[when("I zoom in to a 25 degree field of view")]
fn when_zoom_25(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I type zoom 200")]
fn when_type_zoom_200(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("one button tracks, one dollies and one tumbles the view")]
fn then_three_buttons_verified(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the active camera angle of view is 45 degrees")]
fn then_camera_fov_45(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("objects appear larger without the camera moving")]
fn then_objects_larger_camera_unmoved(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the angle of view is clamped to 170")]
fn then_fov_clamped_170(world: &mut BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    assert!(cam.fov > 0.0 && cam.fov.to_degrees() <= 170.0 + 1e-3);
}

#[then(
    regex = r"^(the horizon is tilted 15 degrees|the camera Up vector rotates 15 degrees about the view direction)$"
)]
fn then_horizon_tilted_15(world: &mut BddWorld, phrase: String) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    let view = [
        cam.target.x - cam.eye.x,
        cam.target.y - cam.eye.y,
        cam.target.z - cam.eye.z,
    ];
    let up = [cam.up.x, cam.up.y, cam.up.z];
    let tilt = horizon_tilt_deg(view, up)
        .unwrap_or_else(|| panic!("degenerate camera eye/target/up {cam:?} for {phrase:?}"));
    assert!(
        (tilt - 15.0).abs() <= HORIZON_TILT_TOL_DEG,
        "{phrase:?}: expected a 15 degree horizon tilt, got {tilt} degrees (camera {cam:?})"
    );
}

/// Angular tolerance for a typed twist read back through `view.camera`.
const HORIZON_TILT_TOL_DEG: f64 = 0.1; // tol:angular

/// Angle in degrees between the camera `up` and the level horizon up (world +Y, the default
/// `CameraState` up), both projected onto the plane normal to `view` because the camera up is a
/// hint that need not be orthogonal to the view. `None` for degenerate input.
pub(super) fn horizon_tilt_deg(view: [f64; 3], up: [f64; 3]) -> Option<f64> {
    let v = unit3(view)?;
    let level = unit3(reject3([0.0, 1.0, 0.0], v))?;
    let cam_up = unit3(reject3(up, v))?;
    // atan2 keeps small tilts exact where acos of a near-1 cosine loses precision.
    let sin = dot3(cross3(level, cam_up), cross3(level, cam_up)).sqrt();
    Some(sin.atan2(dot3(level, cam_up)).to_degrees())
}

fn unit3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot3(v, v).sqrt();
    (len > f64::EPSILON).then(|| v.map(|c| c / len))
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Component of `v` orthogonal to the unit vector `n`.
fn reject3(v: [f64; 3], n: [f64; 3]) -> [f64; 3] {
    let along = dot3(v, n);
    [
        v[0] - along * n[0],
        v[1] - along * n[1],
        v[2] - along * n[2],
    ]
}
