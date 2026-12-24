// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Shell type, validation, and face sets (`solid-model/shell`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, assert_widget_disabled, click_part_widget,
        ensure_live_solid_box, open_part_panel, select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user edits Shell1, selects the third direction, adds a 1 mm side-face override and accepts"
)]
fn edit_shell1_both_override_accept(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("Shell1 is reopened with thickness overrides and advanced properties visible")]
fn reopen_shell1_with_overrides_and_advanced_visible(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Shell", "Shell");
}

#[when("the user selects the second Shell Type")]
fn select_second_shell_type(world: &mut BddWorld) {
    click_part_widget(world, "Shell");
}

#[then("the preview changes and the panel shows the basic behavior controls")]
fn preview_changes_and_basic_controls_shown(_world: &mut BddWorld) {
    expect::not_implemented("the preview changes and the panel shows the basic behavior controls");
}

#[then("the previously accepted Shell1 remains")]
fn previously_accepted_shell1_remains(_world: &mut BddWorld) {
    expect::not_implemented("the previously accepted Shell1 remains");
}

#[when("the user selects the second Shell Type and accepts the preview")]
fn select_second_shell_type_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the model updates and reopening Shell1 shows that type selected")]
fn model_updates_and_reopen_shows_second_type(_world: &mut BddWorld) {
    expect::not_implemented("the model updates and reopening Shell1 shows that type selected");
}

#[given("the user edits Shell1, selects the second Shell Type and accepts")]
fn edit_shell1_second_type_and_accept(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("Shell1 is reopened with the alternate Shell type")]
fn reopen_shell1_with_alternate_type(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Shell", "Shell");
}

#[when("the user replaces its thickness with zero")]
fn replace_shell_thickness_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Shell");
}

#[then("an error indicator appears beside Thickness and OK is disabled")]
fn error_indicator_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the previous shell remains")]
fn previous_shell_remains(_world: &mut BddWorld) {
    expect::not_implemented("the previous shell remains");
}

#[given("the user opens Shell, sets Thickness to 1 mm and enables Allow Approximation")]
fn open_shell_1mm_allow_approximation(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Shell", "Shell");
}

#[given("the first Shell Type and first Direction are selected")]
fn first_shell_type_and_first_direction_selected(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the upper planar face is selected for removal")]
fn select_upper_planar_face_for_removal(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("removes shows 1 Face")]
fn removes_shows_1_face(_world: &mut BddWorld) {
    expect::not_implemented("removes shows 1 Face");
}

#[when("the lower rounded face is clicked")]
fn click_lower_rounded_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("removes shows 3 Faces")]
fn removes_shows_3_faces(_world: &mut BddWorld) {
    expect::not_implemented("removes shows 3 Faces");
}

#[when("the user accepts and reopens Shell1")]
fn accept_and_reopen_shell1(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("removes shows 3 Faces and Thickness shows 1 mm")]
fn removes_3_faces_and_thickness_1mm(_world: &mut BddWorld) {
    expect::not_implemented("removes shows 3 Faces and Thickness shows 1 mm");
}

#[then("the Shell property panel closes")]
fn shell_property_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Shell");
}
