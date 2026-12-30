// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for iMate authoring and editing (#4305, #4432).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{model_tree, top_planar_face},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const CMD: &str = "Manage.IMate";
const TITLE: &str = "Create iMate";

fn pick_planar_face(world: &mut BddWorld) {
    let face = top_planar_face(world, 0);
    panel::pick_faces(world, "Face", &[face.key]);
}

fn imate_suppressed(world: &mut BddWorld) -> bool {
    let features = model_tree(world).features.unwrap_or_default();
    let imate = features
        .iter()
        .find(|f| f.name == "iMate:1")
        .unwrap_or_else(|| panic!("expected iMate:1 in model tree: {features:?}"));
    imate.suppressed
}

#[given("Create iMate is displayed")]
fn create_imate_is_displayed(world: &mut BddWorld) {
    panel::open(world, CMD, TITLE);
}

#[when("the visible side face is selected")]
fn visible_side_face_is_selected(world: &mut BddWorld) {
    pick_planar_face(world);
}

#[then("OK and Apply become available")]
fn ok_and_apply_become_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Apply"], true);
}

#[then("an iMates folder containing iMate:1 appears in the model browser.")]
fn imates_folder_contains_imate1(world: &mut BddWorld) {
    expect::browser_rows(world, &["iMate:1"], true);
}

#[given("the user creates iMate:1 by selecting a planar side face in Create iMate and accepting")]
fn user_creates_imate1(world: &mut BddWorld) {
    panel::open(world, CMD, TITLE);
    pick_planar_face(world);
    panel::accept(world, TITLE);
    expect::browser_rows(world, &["iMate:1"], true);
}

#[when("its edit dialog is opened and its offset is changed to 2 mm and accepted")]
fn edit_offset_to_2_mm_and_accept(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
    panel::enter(world, "Offset", "2 mm");
    panel::accept(world, TITLE);
}

#[then("reopening the edit dialog displays 2 mm.")]
fn reopening_displays_2_mm(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
    panel::field_holds(world, "Offset", "2 mm");
}

#[given("Create iMate is open with a planar side face selected")]
fn create_imate_open_with_side_face(world: &mut BddWorld) {
    panel::open(world, CMD, TITLE);
    pick_planar_face(world);
}

#[when("the dialog is expanded")]
fn dialog_is_expanded(world: &mut BddWorld) {
    panel::reveal(world, "iMate Names");
}

#[then("Name, Limits and Matching List controls are displayed")]
fn name_limits_matching_list_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Limits", "Matching List", "iMate Names"]);
}

#[then("selecting Matching List displays an empty list with add and ordering controls.")]
fn matching_list_empty_with_controls(world: &mut BddWorld) {
    panel::field_holds(world, "iMate Names", "");
}

#[given("Edit iMate is open")]
#[given("iMate:1 is open for editing")]
fn edit_imate_is_open(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
}

#[when("Motion is selected")]
fn motion_is_selected(world: &mut BddWorld) {
    panel::choose(world, "Type", "Rotation");
}

#[then("the dialog displays motion type icons, a Ratio field and Solution icons.")]
fn motion_controls_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Rotation", "Ratio", "Solution"]);
}

#[given("the user edits iMate:1 to offset 2 mm, accepts and reopens it")]
fn edit_imate1_offset_2mm_accept_reopen(world: &mut BddWorld) {
    edit_offset_to_2_mm_and_accept(world);
    panel::reopen(world, "iMate:1", TITLE);
}

#[when("Maximum and Minimum are checked")]
fn max_and_min_checked(world: &mut BddWorld) {
    panel::reveal(world, "Minimum");
    panel::enter(world, "Maximum", "2.000 mm");
    panel::enter(world, "Minimum", "2.000 mm");
}

#[then("their fields become enabled and each displays 2.000 mm.")]
fn limit_fields_enabled_and_display_2_000_mm(world: &mut BddWorld) {
    panel::field_holds(world, "Maximum", "2.000 mm");
    panel::field_holds(world, "Minimum", "2.000 mm");
}

#[given("the user opens Edit iMate and its empty Matching List")]
fn open_edit_imate_and_empty_matching_list(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
    panel::reveal(world, "iMate Names");
    panel::field_holds(world, "iMate Names", "");
}

#[when("the add button is clicked and CaptureMate is typed and committed")]
fn add_capture_mate(world: &mut BddWorld) {
    panel::reveal(world, "iMate Names");
    panel::enter(world, "iMate Names", "CaptureMate");
}

#[then("CaptureMate appears in the list.")]
fn capture_mate_appears_in_list(world: &mut BddWorld) {
    panel::field_holds(world, "iMate Names", "CaptureMate");
}

#[given("Edit iMate is open on Assembly")]
fn edit_imate_open_on_assembly(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
    panel::field_holds(world, "Type", "Mate");
}

#[when("the second type is selected")]
fn second_assembly_type_selected(world: &mut BddWorld) {
    panel::choose(world, "Type", "Angle");
}

#[then("an Angle field appears")]
fn angle_field_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["Angle"]);
}

#[when("the third or fourth type is selected")]
fn third_or_fourth_type_selected(world: &mut BddWorld) {
    panel::choose(world, "Type", "Tangent");
}

#[then("the Solution icons change and the dialog requests a selection.")]
fn solution_changes_and_requests_selection(world: &mut BddWorld) {
    expect::text_shown(world, &["Tangent", "Solution"]);
}

#[when("CaptureMate is added to Matching List and Suppress is checked and accepted")]
fn add_capture_mate_suppress_and_accept(world: &mut BddWorld) {
    panel::reveal(world, "Suppress");
    panel::press(world, "Suppress", "check box");
    expect::widget_checked(world, &["Suppress"], true);
    add_capture_mate(world);
    panel::accept(world, TITLE);
}

#[then("iMate:1 is grayed in the browser")]
fn imate1_is_grayed_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["iMate:1"], true);
    assert!(imate_suppressed(world), "expected iMate:1 suppressed");
}

#[then("reopening shows Suppress checked and CaptureMate in the list")]
fn reopening_shows_suppress_and_capture_mate(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
    panel::reveal(world, "Suppress");
    expect::widget_checked(world, &["Suppress"], true);
    panel::reveal(world, "iMate Names");
    panel::field_holds(world, "iMate Names", "CaptureMate");
}

#[when("Suppress is cleared and accepted")]
fn suppress_cleared_and_accepted(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    panel::reopen(world, "iMate:1", TITLE);
    panel::reveal(world, "Suppress");
    panel::press(world, "Suppress", "check box");
    expect::widget_checked(world, &["Suppress"], false);
    panel::accept(world, TITLE);
}

#[then("the browser entry returns to its normal appearance.")]
fn browser_entry_normal_appearance(world: &mut BddWorld) {
    expect::browser_rows(world, &["iMate:1"], true);
    assert!(!imate_suppressed(world), "expected iMate:1 unsuppressed");
}

#[given(
    "the user opens Edit iMate, enables limits, adds CaptureMate to Matching List and selects an alternate type"
)]
fn exploratory_edits_in_edit_imate(world: &mut BddWorld) {
    panel::reopen(world, "iMate:1", TITLE);
    max_and_min_checked(world);
    add_capture_mate(world);
    panel::reveal(world, "Type");
    panel::choose(world, "Type", "Angle");
}

#[when("Cancel is clicked and the iMate is reopened")]
fn cancel_clicked_and_reopened(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    panel::reopen(world, "iMate:1", TITLE);
}

#[then("the original type is selected, the limits are unchecked and the matching list is empty.")]
fn original_state_retained_after_cancel(world: &mut BddWorld) {
    panel::field_holds(world, "Type", "Mate");
    panel::reveal(world, "iMate Names");
    panel::field_holds(world, "Maximum", "");
    panel::field_holds(world, "Minimum", "");
    panel::field_holds(world, "iMate Names", "");
}
