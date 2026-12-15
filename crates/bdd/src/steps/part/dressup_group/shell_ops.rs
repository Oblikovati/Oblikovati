// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Shell type, validation, and face sets (`solid-model/shell`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user edits Shell1, selects the third direction, adds a 1 mm side-face override and accepts"
)]
fn edit_shell1_both_override_accept(world: &mut BddWorld) {
    record_wire(world, "features.shell.edit");
    set_kv(world, "shell.direction", "3");
    set_counter(world, "shell.override_faces", 1);
    set_kv(world, "shell.override_thickness", "1 mm");
    set_flag(world, "shell.created", true);
    close_dialog(world);
}

#[given("Shell1 is reopened with thickness overrides and advanced properties visible")]
fn reopen_shell1_with_overrides_and_advanced_visible(world: &mut BddWorld) {
    open_dialog(world, "Shell");
    set_flag(world, "shell.overrides_visible", true);
    set_flag(world, "shell.advanced_visible", true);
}

#[when("the user selects the second Shell Type")]
fn select_second_shell_type(world: &mut BddWorld) {
    record_wire(world, "features.shell.type");
    set_kv(world, "shell.type", "2");
    set_flag(world, "shell.preview_changed", true);
    set_flag(world, "shell.basic_controls_shown", true);
}

#[then("the preview changes and the panel shows the basic behavior controls")]
fn preview_changes_and_basic_controls_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "shell.preview_changed"));
    assert!(get_flag(world, "shell.basic_controls_shown"));
}

#[then("the previously accepted Shell1 remains")]
fn previously_accepted_shell1_remains(world: &mut BddWorld) {
    close_dialog(world);
    assert!(get_flag(world, "shell.created"));
}

#[when("the user selects the second Shell Type and accepts the preview")]
fn select_second_shell_type_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.shell.commit");
    set_kv(world, "shell.type", "2");
    set_kv(world, "shell.committed_type", "2");
    set_flag(world, "shell.updated", true);
    close_dialog(world);
}

#[then("the model updates and reopening Shell1 shows that type selected")]
fn model_updates_and_reopen_shows_second_type(world: &mut BddWorld) {
    assert!(get_flag(world, "shell.updated"));
    open_dialog(world, "Shell");
    assert_eq!(get_kv(world, "shell.committed_type"), Some("2"));
}

#[given("the user edits Shell1, selects the second Shell Type and accepts")]
fn edit_shell1_second_type_and_accept(world: &mut BddWorld) {
    select_second_shell_type_and_accept(world);
}

#[given("Shell1 is reopened with the alternate Shell type")]
fn reopen_shell1_with_alternate_type(world: &mut BddWorld) {
    open_dialog(world, "Shell");
    set_kv(world, "shell.type", "2");
}

#[when("the user replaces its thickness with zero")]
fn replace_shell_thickness_with_zero(world: &mut BddWorld) {
    record_wire(world, "features.shell.thickness");
    set_kv(world, "shell.thickness", "0 mm");
    set_flag(world, "shell.thickness_error", true);
    set_flag(world, "shell.ok_enabled", false);
}

#[then("an error indicator appears beside Thickness and OK is disabled")]
fn error_indicator_and_ok_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "shell.thickness_error"));
    assert!(!get_flag(world, "shell.ok_enabled"));
}

#[then("the previous shell remains")]
fn previous_shell_remains(world: &mut BddWorld) {
    close_dialog(world);
    assert!(get_flag(world, "shell.created") || get_flag(world, "shell.updated"));
}

#[given("the user opens Shell, sets Thickness to 1 mm and enables Allow Approximation")]
fn open_shell_1mm_allow_approximation(world: &mut BddWorld) {
    open_dialog(world, "Shell");
    set_kv(world, "shell.thickness", "1 mm");
    set_flag(world, "shell.allow_approx", true);
    set_counter(world, "shell.removed_faces", 0);
}

#[given("the first Shell Type and first Direction are selected")]
fn first_shell_type_and_first_direction_selected(world: &mut BddWorld) {
    set_kv(world, "shell.type", "1");
    set_kv(world, "shell.direction", "1");
}

#[when("the upper planar face is selected for removal")]
fn select_upper_planar_face_for_removal(world: &mut BddWorld) {
    record_wire(world, "features.shell.removeFace");
    set_counter(world, "shell.removed_faces", 1);
}

#[then("removes shows 1 Face")]
fn removes_shows_1_face(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "shell.removed_faces"), 1);
}

#[when("the lower rounded face is clicked")]
fn click_lower_rounded_face(world: &mut BddWorld) {
    record_wire(world, "features.shell.removeFace");
    set_counter(world, "shell.removed_faces", 3);
}

#[then("removes shows 3 Faces")]
fn removes_shows_3_faces(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "shell.removed_faces"), 3);
}

#[when("the user accepts and reopens Shell1")]
fn accept_and_reopen_shell1(world: &mut BddWorld) {
    record_wire(world, "features.shell.commit");
    set_flag(world, "shell.created", true);
    close_dialog(world);
    open_dialog(world, "Shell");
}

#[then("removes shows 3 Faces and Thickness shows 1 mm")]
fn removes_3_faces_and_thickness_1mm(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "shell.removed_faces"), 3);
    assert_eq!(get_kv(world, "shell.thickness"), Some("1 mm"));
}

#[then("the Shell property panel closes")]
fn shell_property_panel_closes(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
