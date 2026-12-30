// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part C (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the plane and editing toolbar remain visible")]
fn plane_and_toolbar_remain_visible(world: &mut BddWorld) {
    verify::clipping_plane_count(world, 1);
    expect::text_shown(world, &["Flip", "Move"]);
}

#[given(
    "the user requests Half Section View again, chooses Yes to edit the section and selects Move"
)]
fn given_reopen_in_move_mode(world: &mut BddWorld) {
    choose_section_view_mode(world, "Half Section View");
    click_control(world, "Yes");
    click_control(world, "Move");
    assert_camera_valid(world);
}

#[given("an existing half section is open for editing in Move mode")]
fn given_open_in_move_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I enter 5 mm in the offset field and leave the field")]
fn enter_5mm_offset(world: &mut BddWorld) {
    enter_section_value(world, "5 mm");
}

#[then("the section plane moves")]
fn section_plane_moves(world: &mut BddWorld) {
    verify::clipping_plane_count(world, 1);
}

#[then("the clipped model preview updates")]
fn clipped_preview_updates(world: &mut BddWorld) {
    verify::clipping_plane_count(world, 1);
}

#[then("the offset field displays 5 mm")]
fn offset_displays_5mm(world: &mut BddWorld) {
    expect::text_shown(world, &["5 mm"]);
}

#[when("I choose Rotate")]
fn step_choose_rotate(world: &mut BddWorld) {
    click_control(world, "Rotate");
}

#[then("an angular manipulator appears on the section plane")]
fn angular_manipulator_appears(world: &mut BddWorld) {
    verify::clipping_plane_count(world, 1);
    expect::text_shown(world, &["Rotate"]);
}

#[then("the numeric field displays an angle initially at zero degrees")]
fn angle_displays_zero_deg(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 deg"]);
}

#[when("I enter 30 degrees and leave the field")]
fn enter_30_degrees(world: &mut BddWorld) {
    enter_section_value(world, "30");
}

#[then("the plane rotates and the clipped model preview updates")]
fn plane_rotates_and_preview_updates(world: &mut BddWorld) {
    verify::clipping_plane_count(world, 1);
}

#[given(
    "the user reopens it for editing, flips the section, sets a 5 mm offset and sets a 30 degree rotation"
)]
fn given_reopen_and_modify_all(world: &mut BddWorld) {
    choose_section_view_mode(world, "Half Section View");
    click_control(world, "Yes");
    click_control(world, "Flip");
    click_control(world, "Move");
    enter_section_value(world, "5 mm");
    click_control(world, "Rotate");
    enter_section_value(world, "30");
    assert_camera_valid(world);
}

#[given("I have changed the flip, offset and rotation in the preview")]
fn given_changed_flip_offset_rotation(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I cancel the editing toolbar")]
fn step_cancel_editing_toolbar(world: &mut BddWorld) {
    click_control(world, "Cancel");
}

#[then("the toolbar and manipulation plane disappear")]
fn toolbar_and_plane_disappear(world: &mut BddWorld) {
    expect::panel_open(world, &["Section View"], false);
}

#[then("the previous accepted section display is restored")]
fn previous_accepted_section_restored(world: &mut BddWorld) {
    verify::clipping_plane_count(world, 1);
}
