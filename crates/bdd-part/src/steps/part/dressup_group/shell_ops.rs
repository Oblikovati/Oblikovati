// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Shell type, validation, and face sets (`solid-model/shell`, #4305).

use super::shell_core::{add_side_override, reopen_shell};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{body_volume_cm3, face_keys, planar_faces},
            preview_view,
            shared::snapshot_primary_body_metrics,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The body and the feature are the same as at the last snapshot.
fn assert_shell_unchanged(world: &BddWorld) {
    expect::browser_rows(world, &["Shell1"], true);
    panel::healthy(world, "Shell1");
    panel::volume_near(world, world.part.last_volume_cm3.expect("accepted volume"));
}

#[given(
    "the user edits Shell1, selects the third direction, adds a 1 mm side-face override and accepts"
)]
fn edit_shell1_both_override_accept(world: &mut BddWorld) {
    reopen_shell(world);
    add_side_override(world);
    panel::accept(world, "Shell");
    panel::healthy(world, "Shell1");
    snapshot_primary_body_metrics(world);
}

#[given("Shell1 is reopened with thickness overrides and advanced properties visible")]
fn reopen_shell1_with_overrides_and_advanced_visible(world: &mut BddWorld) {
    reopen_shell(world);
    expect::field_value(world, "Override Faces", "1 (min 0)");
    expect::field_value(world, "Shell Type", "Sharp");
}

#[when("the user selects the second Shell Type")]
fn select_second_shell_type(world: &mut BddWorld) {
    panel::choose(world, "Shell Type", "Rounded");
}

#[then("the preview changes and the panel shows the basic behavior controls")]
fn preview_changes_and_basic_controls_shown(world: &mut BddWorld) {
    preview_view::shown(world);
    expect::text_shown(world, &["Remove Faces", "Thickness", "Direction"]);
    expect::text_absent(world, &["No preview"]);
}

#[then("the previously accepted Shell1 remains")]
fn previously_accepted_shell1_remains(world: &mut BddWorld) {
    assert_shell_unchanged(world);
}

#[when("the user selects the second Shell Type and accepts the preview")]
fn select_second_shell_type_and_accept(world: &mut BddWorld) {
    snapshot_primary_body_metrics(world);
    panel::press(world, "Outside", "radio button");
    panel::choose(world, "Shell Type", "Rounded");
    preview_view::shown(world);
    panel::accept(world, "Shell");
}

#[then("the model updates and reopening Shell1 shows that type selected")]
fn model_updates_and_reopen_shows_second_type(world: &mut BddWorld) {
    panel::healthy(world, "Shell1");
    let before = world.part.last_volume_cm3.expect("volume before the edit");
    let after = body_volume_cm3(world, 0);
    assert!(
        (after - before).abs() > 0.01,
        "volume: {before} cm3, then {after} cm3"
    );
    reopen_shell(world);
    expect::field_value(world, "Shell Type", "Rounded");
}

#[given("the user edits Shell1, selects the second Shell Type and accepts")]
fn edit_shell1_second_type_and_accept(world: &mut BddWorld) {
    reopen_shell(world);
    panel::choose(world, "Shell Type", "Rounded");
    panel::accept(world, "Shell");
    panel::healthy(world, "Shell1");
    snapshot_primary_body_metrics(world);
}

#[given("Shell1 is reopened with the alternate Shell type")]
fn reopen_shell1_with_alternate_type(world: &mut BddWorld) {
    reopen_shell(world);
    expect::field_value(world, "Shell Type", "Rounded");
}

#[when("the user replaces its thickness with zero")]
fn replace_shell_thickness_with_zero(world: &mut BddWorld) {
    panel::enter(world, "Thickness", "0");
}

#[then("an error indicator appears beside Thickness and OK is disabled")]
fn error_indicator_and_ok_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["field \"thickness\" got"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the previous shell remains")]
fn previous_shell_remains(world: &mut BddWorld) {
    assert_shell_unchanged(world);
}

#[given("the user opens Shell, sets Thickness to 1 mm and enables Allow Approximation")]
fn open_shell_1mm_allow_approximation(world: &mut BddWorld) {
    panel::open(world, "Modify.Shell", "Shell");
    panel::enter(world, "Thickness", "1 mm");
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
}

#[given("the first Shell Type and first Direction are selected")]
fn first_shell_type_and_first_direction_selected(world: &mut BddWorld) {
    expect::field_value(world, "Shell Type", "Sharp");
    expect::widget_checked(world, &["Inside"], true);
}

#[when("the upper planar face is selected for removal")]
fn select_upper_planar_face_for_removal(world: &mut BddWorld) {
    let top = panel::top_face(world);
    panel::pick_faces(world, "Remove Faces", &[top]);
}

#[then("removes shows 1 Face")]
fn removes_shows_1_face(world: &mut BddWorld) {
    expect::field_value(world, "Remove Faces", "1 (min 1)");
}

#[when("the lower rounded face is clicked")]
fn click_lower_rounded_face(world: &mut BddWorld) {
    let flat: Vec<String> = planar_faces(world, 0).into_iter().map(|f| f.key).collect();
    let rounded = face_keys(world, 0)
        .into_iter()
        .find(|key| !flat.contains(key))
        .expect("a rounded face on the filleted body");
    solid_pick::click_face(world, 0, &rounded);
}

#[then("removes shows 3 Faces")]
fn removes_shows_3_faces(world: &mut BddWorld) {
    expect::field_value(world, "Remove Faces", "3 (min 1)");
}

#[when("the user accepts and reopens Shell1")]
fn accept_and_reopen_shell1(world: &mut BddWorld) {
    panel::accept(world, "Shell");
    reopen_shell(world);
}

#[then("removes shows 3 Faces and Thickness shows 1 mm")]
fn removes_3_faces_and_thickness_1mm(world: &mut BddWorld) {
    expect::field_value(world, "Remove Faces", "3 (min 1)");
    expect::field_value(world, "Thickness", "1 mm");
}

#[then("the Shell property panel closes")]
fn shell_property_panel_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Shell"], false);
}
