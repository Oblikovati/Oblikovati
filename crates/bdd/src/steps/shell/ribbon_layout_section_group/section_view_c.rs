// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part C (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the plane and editing toolbar remain visible")]
fn plane_and_toolbar_remain_visible(world: &mut BddWorld) {
    step_check(world, "section_view", "plane_and_toolbar_remain_visible");
}

#[given(
    "the user requests Half Section View again, chooses Yes to edit the section and selects Move"
)]
fn given_reopen_in_move_mode(world: &mut BddWorld) {
    step_op(world, "section_view", "given_reopen_in_move_mode");
}

#[given("an existing half section is open for editing in Move mode")]
fn given_open_in_move_mode(world: &mut BddWorld) {
    step_op(world, "section_view", "given_open_in_move_mode");
}

#[when("I enter 5 mm in the offset field and leave the field")]
fn enter_5mm_offset(world: &mut BddWorld) {
    step_op(world, "section_view", "enter_5mm_offset");
}

#[then("the section plane moves")]
fn section_plane_moves(world: &mut BddWorld) {
    step_check(world, "section_view", "section_plane_moves");
}

#[then("the clipped model preview updates")]
fn clipped_preview_updates(world: &mut BddWorld) {
    step_check(world, "section_view", "clipped_preview_updates");
}

#[then("the offset field displays 5 mm")]
fn offset_displays_5mm(world: &mut BddWorld) {
    step_check(world, "section_view", "offset_displays_5mm");
}

#[when("I choose Rotate")]
fn step_choose_rotate(world: &mut BddWorld) {
    step_op(world, "section_view", "step_choose_rotate");
}

#[then("an angular manipulator appears on the section plane")]
fn angular_manipulator_appears(world: &mut BddWorld) {
    step_check(world, "section_view", "angular_manipulator_appears");
}

#[then("the numeric field displays an angle initially at zero degrees")]
fn angle_displays_zero_deg(world: &mut BddWorld) {
    step_check(world, "section_view", "angle_displays_zero_deg");
}

#[when("I enter 30 degrees and leave the field")]
fn enter_30_degrees(world: &mut BddWorld) {
    step_op(world, "section_view", "enter_30_degrees");
}

#[then("the plane rotates and the clipped model preview updates")]
fn plane_rotates_and_preview_updates(world: &mut BddWorld) {
    step_check(world, "section_view", "plane_rotates_and_preview_updates");
}

#[given(
    "the user reopens it for editing, flips the section, sets a 5 mm offset and sets a 30 degree rotation"
)]
fn given_reopen_and_modify_all(world: &mut BddWorld) {
    step_op(world, "section_view", "given_reopen_and_modify_all");
}

#[given("I have changed the flip, offset and rotation in the preview")]
fn given_changed_flip_offset_rotation(world: &mut BddWorld) {
    step_op(world, "section_view", "given_changed_flip_offset_rotation");
}

#[when("I cancel the editing toolbar")]
fn step_cancel_editing_toolbar(world: &mut BddWorld) {
    step_op(world, "section_view", "step_cancel_editing_toolbar");
}

#[then("the toolbar and manipulation plane disappear")]
fn toolbar_and_plane_disappear(world: &mut BddWorld) {
    step_check(world, "section_view", "toolbar_and_plane_disappear");
}

#[then("the previous accepted section display is restored")]
fn previous_accepted_section_restored(world: &mut BddWorld) {
    step_check(world, "section_view", "previous_accepted_section_restored");
}
