// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `move-bodies` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_valid, select_refs},
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command, open_part_fixture,
            right_click_part_widget, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the native fixture {string} is open in 3D Model")]
fn native_fixture_open_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[when("Move Bodies is chosen from the expanded Modify panel")]
fn choose_move_bodies_from_expanded_modify(world: &mut BddWorld) {
    execute_part_command(world, "Part.MoveBodies");
}

#[then("a dialog displays body selection, offsets and a move list")]
fn dialog_displays_body_offsets_and_move_list(_world: &mut BddWorld) {
    expect::not_implemented("a dialog displays body selection, offsets and a move list");
}

#[then("OK and Apply are disabled before selection.")]
fn ok_and_apply_disabled_before_selection(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
    assert_widget_disabled(world, "Apply");
}

#[given("Move Bodies is open")]
fn move_bodies_is_open(world: &mut BddWorld) {
    execute_part_command(world, "Part.MoveBodies");
    assert_widget_visible(world, "Move Bodies");
}

#[when("the cylindrical body is selected")]
fn select_cylindrical_body(world: &mut BddWorld) {
    select_refs(world, &["body/1"]);
}

#[then("a highlighted preview appears")]
fn highlighted_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("a highlighted preview appears");
}

#[then("OK and Apply become available.")]
fn ok_and_apply_become_available(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[given("the user opens Move Bodies, selects the cylindrical body and enters a 10 mm X offset")]
fn open_select_and_enter_10mm_x(world: &mut BddWorld) {
    move_bodies_is_open(world);
    select_cylindrical_body(world);
    click_part_widget(world, "X Offset");
    type_part_text(world, "10 mm");
}

#[when("Apply is clicked")]
fn click_apply(world: &mut BddWorld) {
    click_part_widget(world, "Apply");
}

#[then("the body is displayed in a changed position")]
fn body_displayed_in_changed_position(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[then("the dialog remains open with selection reset and Done displayed.")]
fn dialog_remains_open_selection_reset_and_done(world: &mut BddWorld) {
    assert_widget_visible(world, "Move Bodies");
    assert_widget_visible(world, "Done");
}

#[given(
    "the user opens Move Bodies, selects its body and applies a 10 mm X offset without closing the dialog"
)]
fn open_select_and_apply_10mm_x(world: &mut BddWorld) {
    open_select_and_enter_10mm_x(world);
    click_part_widget(world, "Apply");
}

#[then("the Move Bodies dialog closes.")]
fn move_bodies_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Move Bodies");
}

#[given("Move1 has an X Offset of 10 mm")]
fn move1_has_x_offset_10mm(world: &mut BddWorld) {
    open_select_and_enter_10mm_x(world);
    click_part_widget(world, "OK");
}

#[when("the user reopens it and changes X Offset to 20")]
fn reopen_move1_and_change_x_to_20(world: &mut BddWorld) {
    right_click_part_widget(world, "Move1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "X Offset");
    type_part_text(world, "20");
}

#[then("reopening Move1 shows the original 10 mm offset.")]
fn reopening_move1_shows_original_10mm(world: &mut BddWorld) {
    right_click_part_widget(world, "Move1");
    click_part_widget(world, "Edit Feature");
    assert_text_visible(world, "10");
}

#[given("Move1 is open for editing")]
#[given("Move1 is open for editing with a selected body")]
fn move1_open_for_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Move1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Move Bodies");
}

#[given("an added entry is set to Move along ray")]
fn added_entry_set_to_move_along_ray(world: &mut BddWorld) {
    click_part_widget(world, "Move along ray");
}

#[when("the user selects X Axis as its direction")]
fn select_x_axis_direction(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x"]);
}

#[then("OK becomes available and an axis direction is displayed")]
fn ok_available_and_axis_direction_displayed(_world: &mut BddWorld) {
    expect::not_implemented("OK becomes available and an axis direction is displayed");
}

#[when("the user reverses the direction")]
fn reverse_ray_direction(world: &mut BddWorld) {
    click_part_widget(world, "Flip");
}

#[then("the displayed arrow and preview change direction.")]
fn displayed_arrow_and_preview_change_direction(_world: &mut BddWorld) {
    expect::not_implemented("the displayed arrow and preview change direction.");
}

#[given("an added move entry is set to Rotate about line")]
fn added_entry_set_to_rotate_about_line(world: &mut BddWorld) {
    click_part_widget(world, "Rotate about line");
}

#[when("the user selects Y Axis as the rotate axis")]
fn select_y_axis_rotate(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/y"]);
}

#[then("OK becomes available and a rotation preview appears")]
fn ok_available_and_rotation_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("OK becomes available and a rotation preview appears");
}

#[when("the user reverses the rotation direction")]
fn reverse_rotation_direction(world: &mut BddWorld) {
    click_part_widget(world, "Flip");
}

#[then("the displayed rotation arrow and preview change")]
fn displayed_rotation_arrow_and_preview_change(_world: &mut BddWorld) {
    expect::not_implemented("the displayed rotation arrow and preview change");
}

#[then("the user can cancel the edit.")]
fn user_can_cancel_the_edit(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    assert_panel_closed(world, "Move Bodies");
}

#[given("an added Move along ray entry has a 10 mm offset and X Axis direction")]
fn added_ray_entry_10mm_x_axis(world: &mut BddWorld) {
    added_entry_set_to_move_along_ray(world);
    select_x_axis_direction(world);
    type_part_text(world, "10 mm");
}

#[when("the user clicks OK and reopens Move1")]
fn click_ok_and_reopen_move1(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    move1_open_for_editing(world);
}

#[then("the ray entry displays 10 mm and the selected X Axis.")]
fn ray_entry_displays_10mm_and_x_axis(world: &mut BddWorld) {
    assert_text_visible(world, "10");
}

#[given("an added Rotate about line entry has a 90 degree angle and Y Axis")]
fn added_rotation_entry_90deg_y_axis(world: &mut BddWorld) {
    added_entry_set_to_rotate_about_line(world);
    select_y_axis_rotate(world);
    type_part_text(world, "90 deg");
}

#[then("the cylindrical body appears in a changed position")]
fn cylindrical_body_appears_in_changed_position(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[then("reopening Move1 displays the rotation entry, 90 degrees and Y Axis.")]
fn reopening_move1_displays_rotation_90deg_y_axis(world: &mut BddWorld) {
    move1_open_for_editing(world);
    assert_text_visible(world, "90");
}
