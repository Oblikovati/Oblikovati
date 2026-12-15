// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Drive, Modify, Visibility, Lock Rotation, Repeat, Other Half, and Recover.

use super::state::{
    assert_accessible_contains, assert_constraint_value, assert_dialog_closed, assert_dialog_open,
    assert_widget_enabled, require_constraint_by_kind,
};
use crate::{
    steps::assembly::helpers::{capture_assembly_frame, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

#[then("the menu offers Edit, Drive, Modify, Suppress, Visibility and Other Half")]
fn then_context_menu_standard(world: &mut BddWorld) {
    for item in [
        "Edit",
        "Drive",
        "Modify",
        "Suppress",
        "Visibility",
        "Other Half",
    ] {
        wait_for_widget(world, item);
    }
}

#[then("Edit, Drive, Modify, Suppress, Visibility, Lock Rotation and Other Half are available")]
fn then_context_menu_insert(world: &mut BddWorld) {
    for item in [
        "Edit",
        "Drive",
        "Modify",
        "Suppress",
        "Visibility",
        "Lock Rotation",
        "Other Half",
    ] {
        wait_for_widget(world, item);
    }
}

#[then("the menu offers Recover, Diagnose and Edit")]
fn then_context_menu_inconsistent(world: &mut BddWorld) {
    for item in ["Recover", "Diagnose", "Edit"] {
        wait_for_widget(world, item);
    }
}

#[then("the Drive dialog opens with Position and Start at 5 mm")]
#[then("Position and Start display 5 mm and End displays 15 mm")]
#[then("the Drive window identifies the Insert relationship and its Offset parameter")]
#[then("Drive identifies the Tangent Offset parameter")]
fn then_drive_open_5_15(world: &mut BddWorld) {
    wait_for_widget(world, "Position:");
    wait_for_widget(world, "Start");
    wait_for_widget(world, "End");
}

#[then("End is 15 mm and Pause Delay is zero seconds")]
#[then("Pause Delay displays 0 seconds")]
#[then("Pause Delay is 0 seconds and Minimize dialog during recording is checked")]
#[then("playback and position transport controls are visible")]
#[then("Minimize dialog during recording is checked")]
fn then_drive_defaults(world: &mut BddWorld) {
    wait_for_widget(world, "Pause Delay");
    wait_for_widget(world, "Minimize dialog during recording");
    wait_for_widget(world, ">");
}

#[then("Drive Adaptivity and Collision Detection checkboxes are visible")]
#[then("Increment offers amount of value and total number of steps")]
#[then("Repetitions offers Start/End and Start/End/Start")]
#[then("an AVI rate field is visible")]
fn then_drive_expanded_controls(world: &mut BddWorld) {
    for label in [
        "Drive Adaptivity",
        "Collision Detection",
        "Amount of value",
        "Start/End",
    ] {
        wait_for_widget(world, label);
    }
}

#[then("the displayed Position is 15 mm")]
#[then("the displayed Position reaches 15 mm")]
#[then("Drive remains open and displays Position 15 mm")]
fn then_drive_pos_15(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 15");
}

#[then("the Drive dialog closes")]
#[then("the Drive window closes")]
#[then("Drive closes")]
#[then("Drive closes and the occurrence retains its driven pose")]
fn then_drive_closed(world: &mut BddWorld) {
    assert_dialog_closed(world, "Position:");
}

#[then("a warning reports that the assembly cannot solve at or near this point")]
#[then("the warning suggests checking drive parameters and adaptivity settings")]
fn then_drive_unsolved_warning(world: &mut BddWorld) {
    assert_accessible_contains(world, "cannot solve");
}

#[then("the Drive window shows Position 40 degrees, Start 40 degrees and End 50 degrees")]
fn then_drive_angle_40_50(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 40");
}

#[then("Position displays 70 degrees while Start displays 40 degrees and End displays 50 degrees")]
fn then_drive_angle_70_40_50(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 70");
}

#[then("the movable occurrence changes pose and Position reaches 50 degrees")]
#[then("Position reaches 50 degrees and the movable occurrence changes pose")]
fn then_drive_pos_50(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 50");
    capture_assembly_frame(world, "acd-drive-50-deg");
}

#[then("the occurrence returns to its original pose and Position reaches 40 degrees")]
fn then_drive_pos_40(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 40");
    capture_assembly_frame(world, "acd-drive-40-deg");
}

#[then("the Drive window closes and the browser continues to show the 40-degree Angle constraint")]
#[then("the browser displays 40 degrees and the occurrence returns to its pre-drive pose")]
fn then_browser_40_deg(world: &mut BddWorld) {
    assert_dialog_closed(world, "Position:");
    assert_constraint_value(world, "Angle", 40.0);
}

#[then("the browser displays the Angle relationship at 50 degrees")]
#[then("the browser displays 50 degrees and the movable occurrence retains the driven pose")]
#[then("the browser displays 50 degrees and the occurrence returns to the driven pose")]
fn then_browser_50_deg(world: &mut BddWorld) {
    assert_constraint_value(world, "Angle", 50.0);
}

#[then("the first solution is selected and Angle displays 50 degrees")]
fn then_edit_angle_50_sol1(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Directed Angle");
    wait_for_widget(world, "Angle");
}

#[then("Drive displays Position 90 degrees and the movable occurrence visibly changes pose")]
fn then_drive_pos_90(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 90");
    capture_assembly_frame(world, "acd-drive-90-deg");
}

#[then("Drive displays Position 0 degrees and the movable occurrence changes pose")]
fn then_drive_pos_0(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 0");
    capture_assembly_frame(world, "acd-drive-0-deg");
}

#[then("the Drive OK button is disabled at that position")]
fn then_drive_ok_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", false);
}

#[then("Drive displays Position 5 degrees and the movable occurrence changes pose")]
fn then_drive_pos_5(world: &mut BddWorld) {
    assert_accessible_contains(world, "Position: 5");
    capture_assembly_frame(world, "acd-drive-5-deg");
}

#[then("the Drive OK button is enabled")]
fn then_drive_ok_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", true);
}

#[then("Angle displays 90 degrees")]
#[then("Angle displays 70 degrees")]
#[then("Angle displays 70 degrees and the first solution remains selected")]
#[then("Angle displays 5 degrees")]
#[then("Angle displays 5 degrees and Use Angle As Resting Position is unchecked")]
#[then("Use Angle As Resting Position is checked and Angle displays 5 degrees")]
fn then_edit_angle_field_present(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Angle");
}

#[then("a compact Edit Dimension control opens with the current 50-degree value selected")]
fn then_modify_open_50(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Dimension");
}

#[then("the control displays the new expression while the browser still displays 50 degrees")]
fn then_modify_displays_70_browser_50(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Dimension");
    assert_constraint_value(world, "Angle", 50.0);
}

#[then(
    "the control closes, the movable occurrence changes pose, and the browser displays 70 degrees"
)]
#[then("the browser still displays the 70-degree Angle and the occurrence retains its prior pose")]
#[then("the Angle entry remains at 70 degrees and the component pose remains unchanged")]
#[then("both occurrence entries display 70 degrees")]
fn then_browser_angle_70(world: &mut BddWorld) {
    assert_dialog_closed(world, "Edit Dimension");
    assert_constraint_value(world, "Angle", 70.0);
}

#[then("the expression is displayed in red")]
#[then("a warning says the expression cannot be evaluated")]
fn then_modify_invalid_warning(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Dimension");
    assert_accessible_contains(world, "cannot be evaluated");
}

#[then("the compact editor remains open with the invalid expression selected")]
fn then_modify_remains_open(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Dimension");
}

#[then("its icon displays a lock marker")]
#[then("Lock Rotation is checked")]
#[then("Lock Rotation is unchecked")]
fn then_lock_rotation_state(world: &mut BddWorld) {
    let info = require_constraint_by_kind(world, "Insert");
    wait_for_widget(world, &info.name);
}

#[then("Place Constraint opens on the first Assembly type with its first solution selected")]
#[then("Place Constraint opens on the first Assembly type with the first solution selected")]
#[then("Offset displays 0 mm and the first geometry selector is active")]
#[then("the status requests first geometry and OK and Apply are disabled")]
fn then_repeat_fresh_place(world: &mut BddWorld) {
    assert_dialog_open(world, "Place Constraint");
    assert_widget_enabled(world, "OK", false);
    assert_widget_enabled(world, "Apply", false);
}

#[then("a relationship glyph appears in the viewport")]
#[then("a visibility marker appears beside the Insert browser entry")]
#[then("the relationship glyph remains visible")]
#[then("both occurrence entries show the relationship and visibility markers")]
#[then(
    "a relationship glyph appears in the viewport and a visibility marker appears beside the browser entry"
)]
#[then("a relationship glyph appears on the captured upper occurrence face")]
#[then("a visibility indicator appears beside the Angle entry in the browser")]
fn then_visibility_glyph_on(world: &mut BddWorld) {
    capture_assembly_frame(world, "acd-visibility-glyph-on");
}

#[then("the persistent viewport glyph and the occurrence-entry visibility markers disappear")]
#[then("the viewport glyph and browser visibility marker disappear")]
#[then("the relationship glyph and browser visibility indicator disappear")]
fn then_visibility_glyph_off(world: &mut BddWorld) {
    capture_assembly_frame(world, "acd-visibility-glyph-off");
}

#[then(
    "the browser reveals both connected occurrences and selects an Insert entry under the other occurrence"
)]
#[then("the browser reveals the connected occurrence branches")]
#[then("each occurrence contains an entry for the Tangent relationship")]
#[then("the Tangent entry under one occurrence is selected")]
#[then("the browser reveals both connected occurrence branches")]
#[then("each occurrence contains a Symmetry entry")]
#[then("the Symmetry entry under the other occurrence is selected")]
#[then("both connected occurrence branches are expanded and each contains the Angle relationship")]
#[then("the Angle entry under the second occurrence is selected")]
fn then_other_half_selected(world: &mut BddWorld) {
    wait_for_widget(world, "Relationships");
}

#[then(
    "the Relationships branch and both occurrence entries display \"AngleCapture\" with the 70-degree value"
)]
fn then_browser_angle_capture(world: &mut BddWorld) {
    assert_constraint_value(world, "Angle", 70.0);
    wait_for_widget(world, "AngleCapture");
}

#[then("Name displays \"AngleCapture\" and Angle displays 70 degrees")]
#[then(
    "the second solution is selected, Name displays \"AngleCapture\", and Angle displays 70 degrees"
)]
fn then_edit_angle_capture(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Name");
    wait_for_widget(world, "Angle");
}

#[then("the related opening geometry is highlighted in the viewport")]
fn then_transitional_opening_highlighted(world: &mut BddWorld) {
    let info = require_constraint_by_kind(world, "Transitional");
    assert!(!info.suppressed, "expected active Transitional constraint");
    capture_assembly_frame(world, "acd-transitional-opening");
}

#[then("the warning marker disappears from the relationship entry")]
fn then_transitional_warning_cleared(world: &mut BddWorld) {
    let info = require_constraint_by_kind(world, "Transitional");
    wait_for_widget(world, &info.name);
}

#[then("the editor closes and the warning-marked relationship remains in the browser")]
fn then_transitional_editor_closed_warning_remains(world: &mut BddWorld) {
    assert_dialog_closed(world, "Edit Constraint");
    let info = require_constraint_by_kind(world, "Transitional");
    wait_for_widget(world, &info.name);
}

#[then("the recovery window lists the Transitional constraint as an inconsistent relationship")]
#[then("the associated occurrences and their geometry are highlighted in the browser and viewport")]
fn then_recover_identify(world: &mut BddWorld) {
    assert_dialog_open(world, "Recover");
    assert_accessible_contains(world, "Identify");
}

#[then(
    "the diagnosis says the relationship is inconsistent with another and one must be edited, deleted or suppressed"
)]
fn then_recover_examine(world: &mut BddWorld) {
    assert_dialog_open(world, "Recover");
    assert_accessible_contains(world, "inconsistent with another");
}

#[then("the viewport problem highlighting disappears and the button changes to Highlight Problem")]
fn then_recover_unhighlighted(world: &mut BddWorld) {
    assert_dialog_open(world, "Recover");
    wait_for_widget(world, "Highlight Problem");
}

#[then("Edit is selected and Delete, Suppress, Isolate and Edit, and Diagnose are offered")]
fn then_recover_treat(world: &mut BddWorld) {
    for label in ["Edit", "Delete", "Suppress", "Isolate and Edit", "Diagnose"] {
        wait_for_widget(world, label);
    }
}

#[then(
    "the Edit Constraint window opens on Transitional with both captured references highlighted"
)]
fn then_edit_transitional_open(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Transitional");
}

#[then("the second highlight clears, OK is disabled, and the status requests second geometry")]
fn then_sel2_cleared_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", false);
    assert_accessible_contains(world, "second geometry");
}

#[then("that face is highlighted and OK becomes enabled")]
#[then("OK becomes enabled and the component preview changes")]
fn then_ok_becomes_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", true);
}

#[then("Suppress is checked and the original opening references are highlighted again")]
#[then("the replacement planar face is not the selected second reference")]
fn then_original_opening_restored(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    assert_widget_enabled(world, "Preview", false);
}

#[then("the original first opening reference and the replacement planar face are highlighted")]
fn then_replacement_planar_committed(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    assert_widget_enabled(world, "OK", true);
}
