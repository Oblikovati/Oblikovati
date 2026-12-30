// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part C (#4307).

use super::common::*;
use super::section_look as look;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the plane and editing toolbar remain visible")]
fn plane_and_toolbar_remain_visible(world: &mut BddWorld) {
    look::expect_plane(world, true);
    look::expect_toolbar(world, true);
}

#[given(
    "the user requests Half Section View again, chooses Yes to edit the section and selects Move"
)]
fn given_reopen_in_move_mode(world: &mut BddWorld) {
    edit_existing_section(world, "Half Section View");
    click_control(world, "Move");
}

#[given("an existing half section is open for editing in Move mode")]
fn given_open_in_move_mode(world: &mut BddWorld) {
    look::expect_toolbar(world, true);
    look::expect_value(world, "0.000 mm");
}

#[when("I enter 5 mm in the offset field and leave the field")]
fn enter_5mm_offset(world: &mut BddWorld) {
    look::keep(world, look::BEFORE);
    enter_section_value(world, "5 mm");
}

#[then("the section plane moves")]
fn section_plane_moves(world: &mut BddWorld) {
    look::expect_as_kept(world, look::BEFORE, false);
    look::expect_plane(world, true);
}

#[then("the clipped model preview updates")]
fn clipped_preview_updates(world: &mut BddWorld) {
    look::expect_as_kept(world, look::BEFORE, false);
    look::expect_cut(world, true);
}

#[then("the offset field displays 5 mm")]
fn offset_displays_5mm(world: &mut BddWorld) {
    look::expect_value(world, "5.000 mm");
}

#[when("I choose Rotate")]
fn step_choose_rotate(world: &mut BddWorld) {
    click_control(world, "Rotate");
}

#[then("an angular manipulator appears on the section plane")]
fn angular_manipulator_appears(world: &mut BddWorld) {
    look::expect_turn_ring(world);
}

#[then("the numeric field displays an angle initially at zero degrees")]
fn angle_displays_zero_deg(world: &mut BddWorld) {
    look::expect_value(world, "0.000 deg");
}

#[when("I enter 30 degrees and leave the field")]
fn enter_30_degrees(world: &mut BddWorld) {
    look::keep(world, look::BEFORE);
    enter_section_value(world, "30");
}

#[then("the plane rotates and the clipped model preview updates")]
fn plane_rotates_and_preview_updates(world: &mut BddWorld) {
    look::expect_as_kept(world, look::BEFORE, false);
    look::expect_cut(world, true);
    look::expect_value(world, "30.000 deg");
}

#[given(
    "the user reopens it for editing, flips the section, sets a 5 mm offset and sets a 30 degree rotation"
)]
fn given_reopen_and_modify_all(world: &mut BddWorld) {
    edit_existing_section(world, "Half Section View");
    click_control(world, "Flip");
    click_control(world, "Move");
    enter_section_value(world, "5 mm");
    click_control(world, "Rotate");
    enter_section_value(world, "30");
}

#[given("I have changed the flip, offset and rotation in the preview")]
fn given_changed_flip_offset_rotation(world: &mut BddWorld) {
    look::expect_as_kept(world, look::ACCEPTED, false);
    look::expect_value(world, "30.000 deg");
}

#[when("I cancel the editing toolbar")]
fn step_cancel_editing_toolbar(world: &mut BddWorld) {
    click_control(world, "Cancel");
}

#[then("the toolbar and manipulation plane disappear")]
fn toolbar_and_plane_disappear(world: &mut BddWorld) {
    look::expect_toolbar(world, false);
    look::expect_plane(world, false);
}

#[then("the previous accepted section display is restored")]
fn previous_accepted_section_restored(world: &mut BddWorld) {
    look::expect_as_kept(world, look::ACCEPTED, true);
}
