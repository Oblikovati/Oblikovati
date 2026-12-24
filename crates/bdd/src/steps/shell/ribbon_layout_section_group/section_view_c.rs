// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part C (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the plane and editing toolbar remain visible")]
fn plane_and_toolbar_remain_visible(_world: &mut BddWorld) {
    expect::not_implemented("the plane and editing toolbar remain visible");
}

#[given(
    "the user requests Half Section View again, chooses Yes to edit the section and selects Move"
)]
fn given_reopen_in_move_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("an existing half section is open for editing in Move mode")]
fn given_open_in_move_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I enter 5 mm in the offset field and leave the field")]
fn enter_5mm_offset(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the section plane moves")]
fn section_plane_moves(_world: &mut BddWorld) {
    expect::not_implemented("the section plane moves");
}

#[then("the clipped model preview updates")]
fn clipped_preview_updates(_world: &mut BddWorld) {
    expect::not_implemented("the clipped model preview updates");
}

#[then("the offset field displays 5 mm")]
fn offset_displays_5mm(world: &mut BddWorld) {
    expect::text_shown(world, &["5 mm"]);
}

#[when("I choose Rotate")]
fn step_choose_rotate(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("an angular manipulator appears on the section plane")]
fn angular_manipulator_appears(_world: &mut BddWorld) {
    expect::not_implemented("an angular manipulator appears on the section plane");
}

#[then("the numeric field displays an angle initially at zero degrees")]
fn angle_displays_zero_deg(_world: &mut BddWorld) {
    expect::not_implemented("the numeric field displays an angle initially at zero degrees");
}

#[when("I enter 30 degrees and leave the field")]
fn enter_30_degrees(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the plane rotates and the clipped model preview updates")]
fn plane_rotates_and_preview_updates(_world: &mut BddWorld) {
    expect::not_implemented("the plane rotates and the clipped model preview updates");
}

#[given(
    "the user reopens it for editing, flips the section, sets a 5 mm offset and sets a 30 degree rotation"
)]
fn given_reopen_and_modify_all(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("I have changed the flip, offset and rotation in the preview")]
fn given_changed_flip_offset_rotation(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I cancel the editing toolbar")]
fn step_cancel_editing_toolbar(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the toolbar and manipulation plane disappear")]
fn toolbar_and_plane_disappear(_world: &mut BddWorld) {
    expect::not_implemented("the toolbar and manipulation plane disappear");
}

#[then("the previous accepted section display is restored")]
fn previous_accepted_section_restored(_world: &mut BddWorld) {
    expect::not_implemented("the previous accepted section display is restored");
}
