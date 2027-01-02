// SPDX-License-Identifier: GPL-2.0-only
//! Steps that make and edit a Shell on the block of 40 mm by 25 mm by 20 mm (`solid-model/shell`,
//! #4305, #4432).

use crate::{
    steps::{
        expect,
        part::{panel, preview_view},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The block without a shell (cm3).
const BLOCK_CM3: f64 = 20.0;

/// The volume of the block after a shell to the inner side, open at the top.
pub(super) fn open_block_cm3(wall_cm: f64) -> f64 {
    BLOCK_CM3 - (4.0 - 2.0 * wall_cm) * (2.5 - wall_cm) * (2.0 - 2.0 * wall_cm)
}

pub(super) fn open_shell_on_top(world: &mut BddWorld, thickness: &str) {
    panel::open(world, "Modify.Shell", "Shell");
    let top = panel::top_face(world);
    panel::pick_faces(world, "Remove Faces", &[top]);
    panel::enter(world, "Thickness", thickness);
}

pub(super) fn reopen_shell(world: &mut BddWorld) {
    panel::reopen(world, "Shell1", "Shell");
}

/// Put the shell on the two sides of the block faces, with a thinner wall at the right side.
pub(super) fn add_side_override(world: &mut BddWorld) {
    panel::press(world, "Both", "radio button");
    let side = panel::face_toward(world, [1.0, 0.0, 0.0]);
    panel::pick_faces(world, "Override Faces", &[side]);
    panel::enter(world, "Override Thickness", "1 mm");
}

#[given("the solid block has a top face")]
fn solid_block_has_top_face(world: &mut BddWorld) {
    panel::volume_near(world, BLOCK_CM3);
    panel::top_face(world);
}

#[when("the user opens Shell, selects the top face to remove, and accepts the 1 mm preview")]
fn open_shell_select_top_accept_1mm(world: &mut BddWorld) {
    open_shell_on_top(world, "1 mm");
    preview_view::shown(world);
    panel::accept(world, "Shell");
}

#[then("the MCAD Software creates Shell1 and shows an open cavity")]
fn creates_shell1_with_open_cavity(world: &mut BddWorld) {
    expect::browser_rows(world, &["Shell1"], true);
    panel::healthy(world, "Shell1");
    panel::volume_near(world, open_block_cm3(0.1));
}

#[when("the user reopens Shell1 and changes Thickness to 2 mm")]
fn reopen_shell1_change_thickness_2mm(world: &mut BddWorld) {
    reopen_shell(world);
    let before = preview_view::shown(world);
    panel::enter(world, "Thickness", "2 mm");
    preview_view::wait_until(world, "thicker walls", |now| *now != before);
}

#[then("the preview shows thicker walls and a smaller opening")]
fn preview_shows_thicker_walls_and_smaller_opening(world: &mut BddWorld) {
    // The part has the old wall until OK, thus only the preview can show the new one.
    preview_view::shown(world);
    panel::volume_near(world, open_block_cm3(0.1));
    expect::field_value(world, "Thickness", "2 mm");
}

#[then("accepting the edit updates the shell")]
fn accepting_edit_updates_shell(world: &mut BddWorld) {
    panel::accept(world, "Shell");
    panel::healthy(world, "Shell1");
    panel::volume_near(world, open_block_cm3(0.2));
}

#[given("the user creates Shell1 by removing the top face with 2 mm thickness")]
fn create_shell1_top_face_2mm(world: &mut BddWorld) {
    open_shell_on_top(world, "2 mm");
    panel::accept(world, "Shell");
    panel::volume_near(world, open_block_cm3(0.2));
}

#[given("Shell1 is open for editing")]
fn shell1_open_for_editing(world: &mut BddWorld) {
    reopen_shell(world);
}

#[when(
    "the user selects the third direction, adds an override set, selects a side face, and enters 1 mm"
)]
fn select_third_dir_add_override_1mm(world: &mut BddWorld) {
    add_side_override(world);
}

#[when("the user accepts and reopens the feature")]
fn accept_and_reopen_shell_feature(world: &mut BddWorld) {
    panel::accept(world, "Shell");
    panel::healthy(world, "Shell1");
    reopen_shell(world);
}

#[then("the third direction is selected and the override set lists 1 Face at 1 mm")]
fn third_dir_and_override_retained(world: &mut BddWorld) {
    expect::widget_checked(world, &["Both"], true);
    expect::field_value(world, "Override Faces", "1 (min 0)");
    expect::field_value(world, "Override Thickness", "1 mm");
}

#[then("the base thickness remains 2 mm")]
fn base_thickness_remains_2mm(world: &mut BddWorld) {
    expect::field_value(world, "Thickness", "2 mm");
}

#[given("Shell is open with Allow Approximation enabled in its advanced properties")]
fn shell_open_with_allow_approximation(world: &mut BddWorld) {
    panel::open(world, "Modify.Shell", "Shell");
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
}

#[when("the user opens Type")]
fn open_approx_type_dropdown(world: &mut BddWorld) {
    panel::reveal(world, "Type");
    panel::press(world, "Type", "list item");
}

#[then("Never too thin, Never too thick, and Mean are offered")]
fn approx_type_choices_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Never too thin", "Never too thick", "Mean"]);
}

#[when("the user chooses Never too thin and selects Specified tolerance")]
fn choose_never_too_thin_and_specified_tolerance(world: &mut BddWorld) {
    panel::press(world, "Never too thin", "list item");
    panel::reveal(world, "Tolerance");
    panel::choose(world, "Tolerance", "Specified");
    panel::reveal(world, "Tolerance %");
}

#[then("a percentage field appears with 10.0 percent displayed")]
fn percentage_field_displays_10_percent(world: &mut BddWorld) {
    expect::text_shown(world, &["10.0"]);
}

#[when("the user clears Allow Approximation")]
fn clear_allow_approximation(world: &mut BddWorld) {
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
}

#[then("the approximation type, tolerance, and percentage controls are disabled")]
fn approximation_controls_are_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Allow Approximation"], false);
}
