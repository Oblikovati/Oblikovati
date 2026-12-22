// SPDX-License-Identifier: GPL-2.0-only
//! Additional When step bindings for Edit Joint orientation flips and Limits confirmation (#4302).

use super::{
    ensure_edit_joint_origins, fast_click as click_widget_live, open_edit_joint,
    toggle_joint_flip_wire,
};
use crate::world::BddWorld;
use cucumber::when;

#[when("the user opens Edit Joint and activates the third control in the Connect group")]
fn when_edit_joint_connect_flip(world: &mut BddWorld) {
    open_edit_joint(world);
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Flip Connect");
}

#[when("the user opens Edit Joint and activates the third control in the Align group")]
fn when_edit_joint_align_flip(world: &mut BddWorld) {
    open_edit_joint(world);
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Invert Align");
}

#[when(
    regex = r#"^the user activates (?:the third icon in the Align group|the same Align icon again|the third control in the Align group)$"#
)]
fn when_toggle_align_flip(world: &mut BddWorld) {
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Invert Align");
}

#[when("the user activates the third icon in the Connected group")]
fn when_toggle_connect_flip(world: &mut BddWorld) {
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Flip Connect");
}

#[when("the user activates the third Connect control again and confirms")]
fn when_toggle_connect_flip_confirm(world: &mut BddWorld) {
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Flip Connect");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^the user confirms the edit and reopens (?:Edit Joint on Limits|the Limits tab|the joint's Limits(?: tab)?)$"#
)]
fn when_confirm_edit_and_reopen_limits(world: &mut BddWorld) {
    ensure_edit_joint_origins(world);
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user confirms and reopens the converted joint")]
fn when_confirm_and_reopen_converted(world: &mut BddWorld) {
    when_confirm_edit_and_reopen_limits(world);
}
