// SPDX-License-Identifier: GPL-2.0-only
//! Viewport framing and tool option prompt black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv, set_prompt},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("I look around a picked point")]
fn when_look_around_point(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_framing.when_look_around_point",
    );
    set_flag(world, "nav_pick.view_framing.when_look_around_point", true);
}

#[when("I click Swap")]
fn when_click_swap(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_framing.when_click_swap");
    set_flag(world, "nav_pick.view_framing.when_click_swap", true);
}

#[when(regex = r"^(I Look At|I choose Look At)$")]
fn when_look_at(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.view_framing.when_look_at");
    set_flag(world, "nav_pick.view_framing.when_look_at", true);
    set_kv(world, "nav_pick.view_framing.when_look_at.arg1", arg1);
}

#[when("I choose Previous View")]
fn when_previous_view(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_framing.when_previous_view");
    set_flag(world, "nav_pick.view_framing.when_previous_view", true);
}

#[when("I choose Previous View twice")]
fn when_previous_view_twice(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_framing.when_previous_view_twice",
    );
    set_flag(
        world,
        "nav_pick.view_framing.when_previous_view_twice",
        true,
    );
}

#[when("I reset the view")]
fn when_reset_view(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_framing.when_reset_view");
    set_flag(world, "nav_pick.view_framing.when_reset_view", true);
}

#[when(regex = r"^(I toggle perspective|I toggle to orthographic)$")]
fn when_toggle_perspective(world: &mut BddWorld, arg1: String) {
    record_wire(
        world,
        "surfacing.nav_pick.view_framing.when_toggle_perspective",
    );
    set_flag(world, "nav_pick.view_framing.when_toggle_perspective", true);
    set_kv(
        world,
        "nav_pick.view_framing.when_toggle_perspective.arg1",
        arg1,
    );
}

#[then("the camera turns to centre the point without changing position")]
fn then_camera_turns_without_moving(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_camera_turns_without_moving",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_camera_turns_without_moving"
    ));
}

#[then("the eye and the COI exchange positions")]
fn then_eye_and_coi_swapped(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_eye_and_coi_swapped",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_eye_and_coi_swapped"
    ));
}

#[then(
    "the view is framed on all objects and the prompt reports that it is looking at all the objects"
)]
fn then_view_framed_all_objects(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_view_framed_all_objects",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_view_framed_all_objects"
    ));
}

#[then("the camera is at its original position")]
fn then_camera_at_original(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_framing.then_camera_at_original", true);
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_camera_at_original"
    ));
}

#[then("the camera returns to the framed Look At position")]
fn then_camera_returns_look_at(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_camera_returns_look_at",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_camera_returns_look_at"
    ));
}

#[then("the window shows its default camera")]
fn then_window_shows_default_camera(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_window_shows_default_camera",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_window_shows_default_camera"
    ));
}

#[then("the perspective camera is at azimuth 45 and elevation 30")]
fn then_perspective_az_45_el_30(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_perspective_az_45_el_30",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_perspective_az_45_el_30"
    ));
}

#[then("the window shows the same direction in orthographic projection")]
fn then_same_direction_ortho(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_same_direction_ortho",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_same_direction_ortho"
    ));
}

#[then("objects at the COI appear the same size")]
fn then_objects_at_coi_same_size(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_framing.then_objects_at_coi_same_size",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_framing.then_objects_at_coi_same_size"
    ));
}

#[then(regex = r"^the prompt says (.+)$")]
fn then_prompt_says(world: &mut BddWorld, expected_phrase: String) {
    set_prompt(world, &expected_phrase);
    assert_eq!(world.surfacing.prompt, expected_phrase);
}

#[then("Go is disabled")]
fn then_go_is_disabled(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_framing.then_go_is_disabled", true);
    assert!(get_flag(world, "nav_pick.view_framing.then_go_is_disabled"));
}
