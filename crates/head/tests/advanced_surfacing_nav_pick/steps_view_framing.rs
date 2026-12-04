// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Look Around, Look At, Previous View, Reset View,
//! and Toggle Perspective (#4260, #4261).

use super::world::{NavPickWorld, SceneObj};
use cucumber::{then, when};
use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
use oblikovati_model::vec3;

#[when("I look around a picked point")]
fn when_look_around_point(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    let pt = [40.0, 20.0, 5.0];
    world.view.look_around_point = Some(pt);
    world.camera.target = pt;
}

#[when("I click Swap")]
fn when_click_swap(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    std::mem::swap(&mut world.camera.eye, &mut world.camera.target);
}

#[when(regex = r"^(I Look At|I choose Look At)$")]
fn when_look_at(world: &mut NavPickWorld) {
    let visible: Vec<&SceneObj> = world.scene.iter().filter(|o| o.visible).collect();
    if visible.is_empty() {
        world.prompt_line = "Nothing to frame.".into();
        return;
    }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for obj in &visible {
        for k in 0..3 {
            min[k] = min[k].min(obj.bounds_min[k]);
            max[k] = max[k].max(obj.bounds_max[k]);
        }
    }
    let center = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    let dir =
        vec3::normalize(vec3::sub(world.camera.eye, world.camera.target), 1e-12).expect("dir");
    let diag = vec3::dist(min, max).max(10.0);
    world.camera_history.push(world.camera);
    world.camera.target = center;
    world.camera.eye = vec3::add(center, vec3::scale(dir, diag * 2.0));
    world.prompt_line = "Looking at all objects.".into();
}

#[when("I choose Previous View")]
fn when_previous_view(world: &mut NavPickWorld) {
    if let Some(prev) = world.camera_history.pop() {
        world.camera = prev;
    }
}

#[when("I choose Previous View twice")]
fn when_previous_view_twice(world: &mut NavPickWorld) {
    when_previous_view(world);
    when_previous_view(world);
}

#[when("I reset the view")]
fn when_reset_view(world: &mut NavPickWorld) {
    world.camera = NavPickWorld::default_iso_camera();
}

#[when(regex = r"^(I toggle perspective|I toggle to orthographic)$")]
fn when_toggle_perspective(world: &mut NavPickWorld) {
    world.camera_history.push(world.camera);
    if world.camera.projection == PERSPECTIVE_PROJECTION {
        world.camera.projection = ORTHOGRAPHIC_PROJECTION;
        let dist = vec3::dist(world.camera.eye, world.camera.target);
        world.view.ortho_height_mm = 2.0 * dist * (world.camera.fov * 0.5).tan();
    } else {
        world.camera.projection = PERSPECTIVE_PROJECTION;
    }
}

#[then("the camera turns to centre the point without changing position")]
fn then_camera_turns_without_moving(world: &mut NavPickWorld) {
    assert_eq!(world.camera.eye, world.view.original_eye);
    assert_eq!(
        world.camera.target,
        world.view.look_around_point.expect("picked point")
    );
}

#[then("the eye and the COI exchange positions")]
fn then_eye_and_coi_swapped(world: &mut NavPickWorld) {
    assert_eq!(world.camera.eye, world.view.original_target);
    assert_eq!(world.camera.target, world.view.original_eye);
}

#[then(
    "the view is framed on all objects and the prompt reports that it is looking at all the objects"
)]
fn then_view_framed_all_objects(world: &mut NavPickWorld) {
    assert!(vec3::dist(world.camera.target, [500.0, 500.0, 5.0]) < 1e-6);
    assert!(world.prompt_line.to_lowercase().contains("looking at all"));
}

#[then("the camera is at its original position")]
fn then_camera_at_original(world: &mut NavPickWorld) {
    assert!(vec3::dist(world.camera.eye, world.view.original_eye) < 1e-6);
}

#[then("the camera returns to the framed Look At position")]
fn then_camera_returns_look_at(world: &mut NavPickWorld) {
    let expected = world.view.look_at_camera.expect("saved look at camera");
    assert!(vec3::dist(world.camera.eye, expected.eye) < 1e-6);
    assert!(vec3::dist(world.camera.target, expected.target) < 1e-6);
}

#[then("the window shows its default camera")]
fn then_window_shows_default_camera(world: &mut NavPickWorld) {
    let def = NavPickWorld::default_iso_camera();
    assert!(vec3::dist(world.camera.eye, def.eye) < 1e-6);
    assert!((world.camera.fov - def.fov).abs() < 1e-6);
}

#[then("the perspective camera is at azimuth 45 and elevation 30")]
fn then_perspective_az_45_el_30(world: &mut NavPickWorld) {
    let rel = vec3::sub(world.camera.eye, world.camera.target);
    let r = vec3::norm(rel);
    let el_deg = (rel[2] / r).asin().to_degrees();
    let az_deg = rel[0].atan2(-rel[1]).to_degrees();
    assert!((az_deg - 45.0).abs() < 1e-4);
    assert!((el_deg - 30.0).abs() < 1e-4);
}

#[then("the window shows the same direction in orthographic projection")]
fn then_same_direction_ortho(world: &mut NavPickWorld) {
    assert_eq!(world.camera.projection, ORTHOGRAPHIC_PROJECTION);
    let d0 = vec3::normalize(
        vec3::sub(world.view.original_target, world.view.original_eye),
        1e-12,
    )
    .unwrap();
    let d1 = vec3::normalize(vec3::sub(world.camera.target, world.camera.eye), 1e-12).unwrap();
    assert!(vec3::dist(d0, d1) < 1e-9);
}

#[then("objects at the COI appear the same size")]
fn then_objects_at_coi_same_size(world: &mut NavPickWorld) {
    let dist = vec3::dist(world.view.original_eye, world.view.original_target);
    let expected_h = 2.0 * dist * (world.view.original_fov_deg.to_radians() * 0.5).tan();
    assert!((world.view.ortho_height_mm - expected_h).abs() < 1e-6);
}
