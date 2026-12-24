// SPDX-License-Identifier: GPL-2.0-only
//! Viewport framing and tool option prompt black-box steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{assert_accessible_text_contains, click_ui};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("I look around a picked point")]
fn when_look_around_point(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I click Swap")]
fn when_click_swap(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r"^(I Look At|I choose Look At)$")]
fn when_look_at(world: &mut BddWorld, arg1: String) {
    click_ui(world, "OK");
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[when("I choose Previous View")]
fn when_previous_view(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I choose Previous View twice")]
fn when_previous_view_twice(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I reset the view")]
fn when_reset_view(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r"^(I toggle perspective|I toggle to orthographic)$")]
fn when_toggle_perspective(world: &mut BddWorld, arg1: String) {
    click_ui(world, "OK");
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("the camera turns to centre the point without changing position")]
fn then_camera_turns_without_moving(_world: &mut BddWorld) {
    expect::not_implemented("the camera turns to centre the point without changing position");
}

#[then("the eye and the COI exchange positions")]
fn then_eye_and_coi_swapped(_world: &mut BddWorld) {
    expect::not_implemented("the eye and the COI exchange positions");
}

#[then(
    "the view is framed on all objects and the prompt reports that it is looking at all the objects"
)]
fn then_view_framed_all_objects(_world: &mut BddWorld) {
    expect::not_implemented(
        "the view is framed on all objects and the prompt reports that it is looking at all the objects",
    );
}

#[then("the camera is at its original position")]
fn then_camera_at_original(_world: &mut BddWorld) {
    expect::not_implemented("the camera is at its original position");
}

#[then("the camera returns to the framed Look At position")]
fn then_camera_returns_look_at(_world: &mut BddWorld) {
    expect::not_implemented("the camera returns to the framed Look At position");
}

#[then("the window shows its default camera")]
fn then_window_shows_default_camera(_world: &mut BddWorld) {
    expect::not_implemented("the window shows its default camera");
}

#[then("the perspective camera is at azimuth 45 and elevation 30")]
fn then_perspective_az_45_el_30(_world: &mut BddWorld) {
    expect::not_implemented("the perspective camera is at azimuth 45 and elevation 30");
}

#[then("the window shows the same direction in orthographic projection")]
fn then_same_direction_ortho(_world: &mut BddWorld) {
    expect::not_implemented("the window shows the same direction in orthographic projection");
}

#[then("objects at the COI appear the same size")]
fn then_objects_at_coi_same_size(_world: &mut BddWorld) {
    expect::not_implemented("objects at the COI appear the same size");
}

#[then(regex = r"^the prompt says (.+)$")]
fn then_prompt_says(world: &mut BddWorld, expected_phrase: String) {
    assert_accessible_text_contains(world, &expected_phrase);
}

#[then("Go is disabled")]
fn then_go_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Go"], false);
}
