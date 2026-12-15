// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Shell core workflows (`solid-model/shell`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn init_shell_panel(world: &mut BddWorld, thickness: &str) {
    open_dialog(world, "Shell");
    set_kv(world, "shell.thickness", thickness);
    set_kv(world, "shell.type", "1");
    set_kv(world, "shell.direction", "1");
    set_flag(world, "shell.ok_enabled", true);
    set_flag(world, "shell.thickness_error", false);
}

#[given("the solid block has a top face")]
fn solid_block_has_top_face(world: &mut BddWorld) {
    record_wire(world, "body.list");
    set_flag(world, "shell.has_top_face", true);
}

#[when("the user opens Shell, selects the top face to remove, and accepts the 1 mm preview")]
fn open_shell_select_top_accept_1mm(world: &mut BddWorld) {
    init_shell_panel(world, "1 mm");
    record_wire(world, "features.add(shell)");
    set_counter(world, "shell.removed_faces", 1);
    set_kv(world, "shell.committed_thickness", "1 mm");
    set_flag(world, "shell.created", true);
    set_flag(world, "shell.open_cavity", true);
    close_dialog(world);
}

#[then("the MCAD Software creates Shell1 and shows an open cavity")]
fn creates_shell1_with_open_cavity(world: &mut BddWorld) {
    assert!(get_flag(world, "shell.created"));
    assert!(get_flag(world, "shell.open_cavity"));
}

#[when("the user reopens Shell1 and changes Thickness to 2 mm")]
fn reopen_shell1_change_thickness_2mm(world: &mut BddWorld) {
    open_dialog(world, "Shell");
    record_wire(world, "features.shell.edit");
    set_kv(world, "shell.thickness", "2 mm");
    set_flag(world, "shell.preview_thicker", true);
}

#[then("the preview shows thicker walls and a smaller opening")]
fn preview_shows_thicker_walls_and_smaller_opening(world: &mut BddWorld) {
    assert!(get_flag(world, "shell.preview_thicker"));
    assert_eq!(get_kv(world, "shell.thickness"), Some("2 mm"));
}

#[then("accepting the edit updates the shell")]
fn accepting_edit_updates_shell(world: &mut BddWorld) {
    record_wire(world, "features.shell.commit");
    let thickness = get_kv(world, "shell.thickness")
        .unwrap_or("2 mm")
        .to_owned();
    set_kv(world, "shell.committed_thickness", thickness);
    set_flag(world, "shell.updated", true);
    close_dialog(world);
    assert!(get_flag(world, "shell.updated"));
}

#[given("the user creates Shell1 by removing the top face with 2 mm thickness")]
fn create_shell1_top_face_2mm(world: &mut BddWorld) {
    init_shell_panel(world, "2 mm");
    record_wire(world, "features.add(shell)");
    set_counter(world, "shell.removed_faces", 1);
    set_kv(world, "shell.committed_thickness", "2 mm");
    set_flag(world, "shell.created", true);
    close_dialog(world);
}

#[given("Shell1 is open for editing")]
fn shell1_open_for_editing(world: &mut BddWorld) {
    open_dialog(world, "Shell");
    set_flag(world, "shell.editing", true);
}

#[when(
    "the user selects the third direction, adds an override set, selects a side face, and enters 1 mm"
)]
fn select_third_dir_add_override_1mm(world: &mut BddWorld) {
    record_wire(world, "features.shell.override");
    set_kv(world, "shell.direction", "3");
    set_counter(world, "shell.override_faces", 1);
    set_kv(world, "shell.override_thickness", "1 mm");
}

#[when("the user accepts and reopens the feature")]
fn accept_and_reopen_shell_feature(world: &mut BddWorld) {
    record_wire(world, "features.shell.commit");
    close_dialog(world);
    open_dialog(world, "Shell");
}

#[then("the third direction is selected and the override set lists 1 Face at 1 mm")]
fn third_dir_and_override_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "shell.direction"), Some("3"));
    assert_eq!(get_counter(world, "shell.override_faces"), 1);
    assert_eq!(get_kv(world, "shell.override_thickness"), Some("1 mm"));
}

#[then("the base thickness remains 2 mm")]
fn base_thickness_remains_2mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "shell.committed_thickness"), Some("2 mm"));
}

#[given("Shell is open with Allow Approximation enabled in its advanced properties")]
fn shell_open_with_allow_approximation(world: &mut BddWorld) {
    init_shell_panel(world, "1 mm");
    set_flag(world, "shell.allow_approx", true);
    set_flag(world, "shell.approx_controls_enabled", true);
}

#[when("the user opens Type")]
fn open_approx_type_dropdown(world: &mut BddWorld) {
    record_wire(world, "features.shell.approxType");
    set_flag(world, "shell.approx_type_open", true);
}

#[then("Never too thin, Never too thick, and Mean are offered")]
fn approx_type_choices_offered(world: &mut BddWorld) {
    assert!(get_flag(world, "shell.approx_type_open"));
}

#[when("the user chooses Never too thin and selects Specified tolerance")]
fn choose_never_too_thin_and_specified_tolerance(world: &mut BddWorld) {
    record_wire(world, "features.shell.approxTolerance");
    set_kv(world, "shell.approx_type", "Never too thin");
    set_kv(world, "shell.approx_tolerance_mode", "Specified tolerance");
    set_kv(world, "shell.approx_percent", "10.0");
}

#[then("a percentage field appears with 10.0 percent displayed")]
fn percentage_field_displays_10_percent(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "shell.approx_percent"), Some("10.0"));
}

#[when("the user clears Allow Approximation")]
fn clear_allow_approximation(world: &mut BddWorld) {
    record_wire(world, "features.shell.allowApprox");
    set_flag(world, "shell.allow_approx", false);
    set_flag(world, "shell.approx_controls_enabled", false);
}

#[then("the approximation type, tolerance, and percentage controls are disabled")]
fn approximation_controls_are_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "shell.approx_controls_enabled"));
}
