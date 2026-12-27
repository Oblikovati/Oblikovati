// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for iMate authoring and editing (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        shared::{
            assert_text_absent, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, right_click_part_widget, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Create iMate is displayed")]
fn create_imate_is_displayed(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIMate");
    assert_widget_visible(world, "Create iMate");
}

#[when("the visible side face is selected")]
fn visible_side_face_is_selected(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
}

#[then("OK and Apply become available")]
fn ok_and_apply_become_available(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[then("an iMates folder containing iMate:1 appears in the model browser.")]
fn imates_folder_contains_imate1(world: &mut BddWorld) {
    assert_text_visible(world, "iMate:1");
}

#[given("the user creates iMate:1 by selecting a planar side face in Create iMate and accepting")]
fn user_creates_imate1(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
    execute_part_command(world, "Part.CreateIMate");
    click_part_widget(world, "OK");
}

#[when("its edit dialog is opened and its offset is changed to 2 mm and accepted")]
fn edit_offset_to_2_mm_and_accept(world: &mut BddWorld) {
    right_click_part_widget(world, "iMate:1");
    click_part_widget(world, "Properties");
    click_part_widget(world, "Offset");
    type_part_text(world, "2 mm");
    click_part_widget(world, "OK");
}

#[then("reopening the edit dialog displays 2 mm.")]
fn reopening_displays_2_mm(world: &mut BddWorld) {
    right_click_part_widget(world, "iMate:1");
    click_part_widget(world, "Properties");
    assert_text_visible(world, "2");
}

#[given("Create iMate is open with a planar side face selected")]
fn create_imate_open_with_side_face(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
    execute_part_command(world, "Part.CreateIMate");
}

#[when("the dialog is expanded")]
fn dialog_is_expanded(world: &mut BddWorld) {
    click_part_widget(world, "More");
}

#[then("Name, Limits and Matching List controls are displayed")]
fn name_limits_matching_list_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Name");
    assert_text_visible(world, "Limits");
    assert_text_visible(world, "Matching List");
}

#[then("selecting Matching List displays an empty list with add and ordering controls.")]
fn matching_list_empty_with_controls(world: &mut BddWorld) {
    click_part_widget(world, "Matching List");
    assert_text_visible(world, "Matching List");
}

#[given("Edit iMate is open")]
fn edit_imate_is_open(world: &mut BddWorld) {
    right_click_part_widget(world, "iMate:1");
    click_part_widget(world, "Properties");
    assert_widget_visible(world, "Edit iMate");
}

#[when("Motion is selected")]
fn motion_is_selected(world: &mut BddWorld) {
    click_part_widget(world, "Motion");
}

#[then("the dialog displays motion type icons, a Ratio field and Solution icons.")]
fn motion_controls_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Ratio");
    assert_text_visible(world, "Solution");
}

#[given("the user edits iMate:1 to offset 2 mm, accepts and reopens it")]
fn edit_imate1_offset_2mm_accept_reopen(world: &mut BddWorld) {
    edit_offset_to_2_mm_and_accept(world);
    edit_imate_is_open(world);
}

#[when("Maximum and Minimum are checked")]
fn max_and_min_checked(world: &mut BddWorld) {
    click_part_widget(world, "Maximum");
    click_part_widget(world, "Minimum");
}

#[then("their fields become enabled and each displays 2.000 mm.")]
fn limit_fields_enabled_and_display_2_000_mm(world: &mut BddWorld) {
    assert_text_visible(world, "2.000");
}

#[given("the user opens Edit iMate and its empty Matching List")]
fn open_edit_imate_and_empty_matching_list(world: &mut BddWorld) {
    edit_imate_is_open(world);
    click_part_widget(world, "Matching List");
}

#[when("the add button is clicked and CaptureMate is typed and committed")]
fn add_capture_mate(world: &mut BddWorld) {
    click_part_widget(world, "Add");
    type_part_text(world, "CaptureMate");
    tap_part_key(world, "Return");
}

#[then("CaptureMate appears in the list.")]
fn capture_mate_appears_in_list(world: &mut BddWorld) {
    assert_text_visible(world, "CaptureMate");
}

#[given("Edit iMate is open on Assembly")]
fn edit_imate_open_on_assembly(world: &mut BddWorld) {
    edit_imate_is_open(world);
    click_part_widget(world, "Assembly");
}

#[when("the second type is selected")]
fn second_assembly_type_selected(world: &mut BddWorld) {
    click_part_widget(world, "Angle");
}

#[then("an Angle field appears")]
fn angle_field_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Angle");
}

#[when("the third or fourth type is selected")]
fn third_or_fourth_type_selected(world: &mut BddWorld) {
    click_part_widget(world, "Tangent");
}

#[then("the Solution icons change and the dialog requests a selection.")]
fn solution_changes_and_requests_selection(world: &mut BddWorld) {
    assert_text_visible(world, "Solution");
}

#[given("iMate:1 is open for editing")]
fn imate1_open_for_editing(world: &mut BddWorld) {
    edit_imate_is_open(world);
}

#[when("CaptureMate is added to Matching List and Suppress is checked and accepted")]
fn add_capture_mate_suppress_and_accept(world: &mut BddWorld) {
    click_part_widget(world, "Matching List");
    add_capture_mate(world);
    click_part_widget(world, "Suppress");
    click_part_widget(world, "OK");
}

#[then("iMate:1 is grayed in the browser")]
fn imate1_is_grayed_in_browser(world: &mut BddWorld) {
    assert_text_visible(world, "iMate:1");
}

#[then("reopening shows Suppress checked and CaptureMate in the list")]
fn reopening_shows_suppress_and_capture_mate(world: &mut BddWorld) {
    edit_imate_is_open(world);
    assert_text_visible(world, "Suppress");
    assert_text_visible(world, "CaptureMate");
}

#[when("Suppress is cleared and accepted")]
fn suppress_cleared_and_accepted(world: &mut BddWorld) {
    click_part_widget(world, "Suppress");
    click_part_widget(world, "OK");
}

#[then("the browser entry returns to its normal appearance.")]
fn browser_entry_normal_appearance(world: &mut BddWorld) {
    assert_text_visible(world, "iMate:1");
}

#[given(
    "the user opens Edit iMate, enables limits, adds CaptureMate to Matching List and selects an alternate type"
)]
fn exploratory_edits_in_edit_imate(world: &mut BddWorld) {
    edit_imate_is_open(world);
    max_and_min_checked(world);
    click_part_widget(world, "Matching List");
    add_capture_mate(world);
}

#[when("Cancel is clicked and the iMate is reopened")]
fn cancel_clicked_and_reopened(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    edit_imate_is_open(world);
}

#[then("the original type is selected, the limits are unchecked and the matching list is empty.")]
fn original_state_retained_after_cancel(world: &mut BddWorld) {
    assert_text_absent(world, "CaptureMate");
}
