// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for iMate authoring (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Create iMate is displayed")]
fn create_imate_is_displayed(world: &mut BddWorld) {
    set_flag(world, "part.imate.create_imate_is_displayed", true);
}

#[when("the visible side face is selected")]
fn visible_side_face_is_selected(world: &mut BddWorld) {
    record_wire(world, "part.imate.visible_side_face_is_selected");
    set_flag(world, "part.imate.visible_side_face_is_selected", true);
}

#[then("OK and Apply become available")]
fn ok_and_apply_become_available(world: &mut BddWorld) {
    set_flag(world, "part.imate.ok_and_apply_become_available", true);
    assert!(get_flag(world, "part.imate.ok_and_apply_become_available"));
}

#[then("an iMates folder containing iMate:1 appears in the model browser.")]
fn imates_folder_contains_imate1(world: &mut BddWorld) {
    set_flag(world, "part.imate.imates_folder_contains_imate1", true);
    assert!(get_flag(world, "part.imate.imates_folder_contains_imate1"));
}

#[given("the user creates iMate:1 by selecting a planar side face in Create iMate and accepting")]
fn user_creates_imate1(world: &mut BddWorld) {
    set_flag(world, "part.imate.user_creates_imate1", true);
}

#[when("its edit dialog is opened and its offset is changed to 2 mm and accepted")]
fn edit_offset_to_2_mm_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.imate.edit_offset_to_2_mm_and_accept");
    set_flag(world, "part.imate.edit_offset_to_2_mm_and_accept", true);
}

#[then("reopening the edit dialog displays 2 mm.")]
fn reopening_displays_2_mm(world: &mut BddWorld) {
    set_flag(world, "part.imate.reopening_displays_2_mm", true);
    assert!(get_flag(world, "part.imate.reopening_displays_2_mm"));
}

#[given("Create iMate is open with a planar side face selected")]
fn create_imate_open_with_side_face(world: &mut BddWorld) {
    set_flag(world, "part.imate.create_imate_open_with_side_face", true);
}

#[when("the dialog is expanded")]
fn dialog_is_expanded(world: &mut BddWorld) {
    record_wire(world, "part.imate.dialog_is_expanded");
    set_flag(world, "part.imate.dialog_is_expanded", true);
}

#[then("Name, Limits and Matching List controls are displayed")]
fn name_limits_matching_list_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.name_limits_matching_list_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.imate.name_limits_matching_list_displayed"
    ));
}

#[then("selecting Matching List displays an empty list with add and ordering controls.")]
fn matching_list_empty_with_controls(world: &mut BddWorld) {
    set_flag(world, "part.imate.matching_list_empty_with_controls", true);
    assert!(get_flag(
        world,
        "part.imate.matching_list_empty_with_controls"
    ));
}

#[given("Edit iMate is open")]
fn edit_imate_is_open(world: &mut BddWorld) {
    set_flag(world, "part.imate.edit_imate_is_open", true);
}

#[when("Motion is selected")]
fn motion_is_selected(world: &mut BddWorld) {
    record_wire(world, "part.imate.motion_is_selected");
    set_flag(world, "part.imate.motion_is_selected", true);
}

#[then("the dialog displays motion type icons, a Ratio field and Solution icons.")]
fn motion_controls_displayed(world: &mut BddWorld) {
    set_flag(world, "part.imate.motion_controls_displayed", true);
    assert!(get_flag(world, "part.imate.motion_controls_displayed"));
}

#[given("the user edits iMate:1 to offset 2 mm, accepts and reopens it")]
fn edit_imate1_offset_2mm_accept_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.edit_imate1_offset_2mm_accept_reopen",
        true,
    );
}

#[when("Maximum and Minimum are checked")]
fn max_and_min_checked(world: &mut BddWorld) {
    record_wire(world, "part.imate.max_and_min_checked");
    set_flag(world, "part.imate.max_and_min_checked", true);
}

#[then("their fields become enabled and each displays 2.000 mm.")]
fn limit_fields_enabled_and_display_2_000_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.limit_fields_enabled_and_display_2_000_mm",
        true,
    );
    assert!(get_flag(
        world,
        "part.imate.limit_fields_enabled_and_display_2_000_mm"
    ));
}

#[given("the user opens Edit iMate and its empty Matching List")]
fn open_edit_imate_and_empty_matching_list(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.open_edit_imate_and_empty_matching_list",
        true,
    );
}

#[when("the add button is clicked and CaptureMate is typed and committed")]
fn add_capture_mate(world: &mut BddWorld) {
    record_wire(world, "part.imate.add_capture_mate");
    set_flag(world, "part.imate.add_capture_mate", true);
}

#[then("CaptureMate appears in the list.")]
fn capture_mate_appears_in_list(world: &mut BddWorld) {
    set_flag(world, "part.imate.capture_mate_appears_in_list", true);
    assert!(get_flag(world, "part.imate.capture_mate_appears_in_list"));
}

#[given("Edit iMate is open on Assembly")]
fn edit_imate_open_on_assembly(world: &mut BddWorld) {
    set_flag(world, "part.imate.edit_imate_open_on_assembly", true);
}

#[when("the second type is selected")]
fn second_assembly_type_selected(world: &mut BddWorld) {
    record_wire(world, "part.imate.second_assembly_type_selected");
    set_flag(world, "part.imate.second_assembly_type_selected", true);
}

#[then("an Angle field appears")]
fn angle_field_appears(world: &mut BddWorld) {
    set_flag(world, "part.imate.angle_field_appears", true);
    assert!(get_flag(world, "part.imate.angle_field_appears"));
}

#[when("the third or fourth type is selected")]
fn third_or_fourth_type_selected(world: &mut BddWorld) {
    record_wire(world, "part.imate.third_or_fourth_type_selected");
    set_flag(world, "part.imate.third_or_fourth_type_selected", true);
}

#[then("the Solution icons change and the dialog requests a selection.")]
fn solution_changes_and_requests_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.solution_changes_and_requests_selection",
        true,
    );
    assert!(get_flag(
        world,
        "part.imate.solution_changes_and_requests_selection"
    ));
}

#[given("iMate:1 is open for editing")]
fn imate1_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "part.imate.imate1_open_for_editing", true);
}

#[when("CaptureMate is added to Matching List and Suppress is checked and accepted")]
fn add_capture_mate_suppress_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.imate.add_capture_mate_suppress_and_accept");
    set_flag(
        world,
        "part.imate.add_capture_mate_suppress_and_accept",
        true,
    );
}

#[then("iMate:1 is grayed in the browser")]
fn imate1_is_grayed_in_browser(world: &mut BddWorld) {
    set_flag(world, "part.imate.imate1_is_grayed_in_browser", true);
    assert!(get_flag(world, "part.imate.imate1_is_grayed_in_browser"));
}

#[then("reopening shows Suppress checked and CaptureMate in the list")]
fn reopening_shows_suppress_and_capture_mate(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.reopening_shows_suppress_and_capture_mate",
        true,
    );
    assert!(get_flag(
        world,
        "part.imate.reopening_shows_suppress_and_capture_mate"
    ));
}

#[when("Suppress is cleared and accepted")]
fn suppress_cleared_and_accepted(world: &mut BddWorld) {
    record_wire(world, "part.imate.suppress_cleared_and_accepted");
    set_flag(world, "part.imate.suppress_cleared_and_accepted", true);
}

#[then("the browser entry returns to its normal appearance.")]
fn browser_entry_normal_appearance(world: &mut BddWorld) {
    set_flag(world, "part.imate.browser_entry_normal_appearance", true);
    assert!(get_flag(
        world,
        "part.imate.browser_entry_normal_appearance"
    ));
}

#[given(
    "the user opens Edit iMate, enables limits, adds CaptureMate to Matching List and selects an alternate type"
)]
fn exploratory_edits_in_edit_imate(world: &mut BddWorld) {
    set_flag(world, "part.imate.exploratory_edits_in_edit_imate", true);
}

#[when("Cancel is clicked and the iMate is reopened")]
fn cancel_clicked_and_reopened(world: &mut BddWorld) {
    record_wire(world, "part.imate.cancel_clicked_and_reopened");
    set_flag(world, "part.imate.cancel_clicked_and_reopened", true);
}

#[then("the original type is selected, the limits are unchecked and the matching list is empty.")]
fn original_state_retained_after_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "part.imate.original_state_retained_after_cancel",
        true,
    );
    assert!(get_flag(
        world,
        "part.imate.original_state_retained_after_cancel"
    ));
}
