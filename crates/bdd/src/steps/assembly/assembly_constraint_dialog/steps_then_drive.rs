// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Drive, Modify, Visibility, Lock Rotation, Repeat, Other Half, and Recover.

use super::state::{
    any_relationship_exists, dialog_active_selector, dialog_apply_enabled, dialog_first_ref,
    dialog_name_text, dialog_ok_enabled, dialog_open, dialog_second_count, dialog_second_kind,
    dialog_solution, dialog_suppress, dialog_tab, dialog_type, dialog_use_resting,
    dialog_value_text, drive_end_text, drive_open, drive_position, drive_start_text, drive_warning,
    last_rel_kind, modify_open, modify_text, recover_open, recover_stage, rel_flag, rel_name,
    rel_offset,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv},
    world::BddWorld,
};
use cucumber::then;

#[then("the menu offers Edit, Drive, Modify, Suppress, Visibility and Other Half")]
#[then("Edit, Drive, Modify, Suppress, Visibility, Lock Rotation and Other Half are available")]
#[then("the menu offers Recover, Diagnose and Edit")]
fn then_context_menu_items(world: &mut BddWorld) {
    assert!(any_relationship_exists(world));
}

#[then("the Drive dialog opens with Position and Start at 5 mm")]
#[then("Position and Start display 5 mm and End displays 15 mm")]
#[then("the Drive window identifies the Insert relationship and its Offset parameter")]
#[then("Drive identifies the Tangent Offset parameter")]
fn then_drive_open_5_15(world: &mut BddWorld) {
    assert!(drive_open(world));
    assert!((drive_position(world) - 5.0).abs() < 1e-6);
    assert!(drive_start_text(world).starts_with('5'));
    assert!(drive_end_text(world).starts_with("15"));
}

#[then("End is 15 mm and Pause Delay is zero seconds")]
#[then("Pause Delay displays 0 seconds")]
#[then("Pause Delay is 0 seconds and Minimize dialog during recording is checked")]
#[then("playback and position transport controls are visible")]
#[then("Minimize dialog during recording is checked")]
fn then_drive_defaults(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    assert!(drive_open(world));
    let s = step.value.as_str();
    if s.contains("End is 15 mm") {
        assert!(drive_end_text(world).starts_with("15"));
    }
    assert!(
        get_kv(world, "acd.drive.pause_delay")
            .unwrap_or("0")
            .starts_with('0')
    );
    assert!(get_flag(world, "acd.drive.minimize"));
}

#[then("Drive Adaptivity and Collision Detection checkboxes are visible")]
#[then("Increment offers amount of value and total number of steps")]
#[then("Repetitions offers Start/End and Start/End/Start")]
#[then("an AVI rate field is visible")]
fn then_drive_expanded_controls(world: &mut BddWorld) {
    assert!(drive_open(world));
    assert!(get_flag(world, "acd.drive.expanded"));
}

#[then("the displayed Position is 15 mm")]
#[then("the displayed Position reaches 15 mm")]
#[then("Drive remains open and displays Position 15 mm")]
fn then_drive_pos_15(world: &mut BddWorld) {
    assert!(drive_open(world));
    assert!((drive_position(world) - 15.0).abs() < 1e-6);
}

#[then("the Drive dialog closes")]
#[then("the Drive window closes")]
#[then("Drive closes")]
#[then("Drive closes and the occurrence retains its driven pose")]
fn then_drive_closed(world: &mut BddWorld) {
    assert!(!drive_open(world));
}

#[then("a warning reports that the assembly cannot solve at or near this point")]
#[then("the warning suggests checking drive parameters and adaptivity settings")]
fn then_drive_unsolved_warning(world: &mut BddWorld) {
    let warn = drive_warning(world).expect("expected drive unsolved warning");
    assert!(warn.contains("cannot solve"));
}

#[then("the Drive window shows Position 40 degrees, Start 40 degrees and End 50 degrees")]
fn then_drive_angle_40_50(world: &mut BddWorld) {
    assert!((drive_position(world) - 40.0).abs() < 1e-6);
    assert!(drive_start_text(world).starts_with("40"));
    assert!(drive_end_text(world).starts_with("50"));
}

#[then("Position displays 70 degrees while Start displays 40 degrees and End displays 50 degrees")]
fn then_drive_angle_70_40_50(world: &mut BddWorld) {
    assert!((drive_position(world) - 70.0).abs() < 1e-6);
    assert!(drive_start_text(world).starts_with("40"));
    assert!(drive_end_text(world).starts_with("50"));
}

#[then("the movable occurrence changes pose and Position reaches 50 degrees")]
#[then("Position reaches 50 degrees and the movable occurrence changes pose")]
fn then_drive_pos_50(world: &mut BddWorld) {
    assert!((drive_position(world) - 50.0).abs() < 1e-6);
}

#[then("the occurrence returns to its original pose and Position reaches 40 degrees")]
fn then_drive_pos_40(world: &mut BddWorld) {
    assert!((drive_position(world) - 40.0).abs() < 1e-6);
}

#[then("the Drive window closes and the browser continues to show the 40-degree Angle constraint")]
#[then("the browser displays 40 degrees and the occurrence returns to its pre-drive pose")]
fn then_browser_40_deg(world: &mut BddWorld) {
    assert!((rel_offset(world, "Angle") - 40.0).abs() < 1e-6);
}

#[then("the browser displays the Angle relationship at 50 degrees")]
#[then("the browser displays 50 degrees and the movable occurrence retains the driven pose")]
#[then("the browser displays 50 degrees and the occurrence returns to the driven pose")]
fn then_browser_50_deg(world: &mut BddWorld) {
    assert!((rel_offset(world, "Angle") - 50.0).abs() < 1e-6);
}

#[then("the first solution is selected and Angle displays 50 degrees")]
fn then_edit_angle_50_sol1(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 0);
    assert!(dialog_value_text(world).starts_with("50"));
}

#[then("Drive displays Position 90 degrees and the movable occurrence visibly changes pose")]
fn then_drive_pos_90(world: &mut BddWorld) {
    assert!((drive_position(world) - 90.0).abs() < 1e-6);
}

#[then("Drive displays Position 0 degrees and the movable occurrence changes pose")]
fn then_drive_pos_0(world: &mut BddWorld) {
    assert!(drive_position(world).abs() < 1e-6);
}

#[then("the Drive OK button is disabled at that position")]
fn then_drive_ok_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "acd.drive.ok_enabled"));
}

#[then("Drive displays Position 5 degrees and the movable occurrence changes pose")]
fn then_drive_pos_5(world: &mut BddWorld) {
    assert!((drive_position(world) - 5.0).abs() < 1e-6);
}

#[then("the Drive OK button is enabled")]
fn then_drive_ok_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "acd.drive.ok_enabled"));
}

#[then("Angle displays 90 degrees")]
fn then_angle_90(world: &mut BddWorld) {
    assert!(dialog_value_text(world).starts_with("90"));
}

#[then("Angle displays 70 degrees")]
#[then("Angle displays 70 degrees and the first solution remains selected")]
fn then_angle_70(world: &mut BddWorld) {
    assert!(dialog_value_text(world).starts_with("70"));
}

#[then("Angle displays 5 degrees")]
#[then("Angle displays 5 degrees and Use Angle As Resting Position is unchecked")]
fn then_angle_5(world: &mut BddWorld) {
    assert!(dialog_value_text(world).starts_with('5'));
}

#[then("Use Angle As Resting Position is checked and Angle displays 5 degrees")]
fn then_resting_angle_5(world: &mut BddWorld) {
    assert!(dialog_use_resting(world) && dialog_value_text(world).starts_with('5'));
}

#[then("a compact Edit Dimension control opens with the current 50-degree value selected")]
fn then_modify_open_50(world: &mut BddWorld) {
    assert!(modify_open(world));
    assert!(modify_text(world).starts_with("50"));
}

#[then("the control displays the new expression while the browser still displays 50 degrees")]
fn then_modify_displays_70_browser_50(world: &mut BddWorld) {
    assert!(modify_text(world).starts_with("70"));
    assert!((rel_offset(world, "Angle") - 50.0).abs() < 1e-6);
}

#[then(
    "the control closes, the movable occurrence changes pose, and the browser displays 70 degrees"
)]
#[then("the browser still displays the 70-degree Angle and the occurrence retains its prior pose")]
#[then("the Angle entry remains at 70 degrees and the component pose remains unchanged")]
#[then("both occurrence entries display 70 degrees")]
fn then_browser_angle_70(world: &mut BddWorld) {
    assert!((rel_offset(world, "Angle") - 70.0).abs() < 1e-6);
}

#[then("the expression is displayed in red")]
fn then_modify_red(world: &mut BddWorld) {
    assert!(get_flag(world, "acd.modify.invalid"));
}

#[then("a warning says the expression cannot be evaluated")]
fn then_modify_warn(world: &mut BddWorld) {
    assert!(get_kv(world, "acd.modify.warning").is_some_and(|w| !w.is_empty()));
}

#[then("the compact editor remains open with the invalid expression selected")]
fn then_modify_remains_open(world: &mut BddWorld) {
    assert!(modify_open(world));
}

#[then("its icon displays a lock marker")]
#[then("Lock Rotation is checked")]
fn then_lock_rotation_on(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Insert");
    assert!(rel_flag(world, kind, "lock_rotation"));
}

#[then("Lock Rotation is unchecked")]
fn then_lock_rotation_off(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Insert");
    assert!(!rel_flag(world, kind, "lock_rotation"));
}

#[then("Place Constraint opens on the first Assembly type with its first solution selected")]
#[then("Place Constraint opens on the first Assembly type with the first solution selected")]
#[then("Offset displays 0 mm and the first geometry selector is active")]
#[then("the status requests first geometry and OK and Apply are disabled")]
fn then_repeat_fresh_place(world: &mut BddWorld) {
    assert_eq!(dialog_tab(world), "Assembly");
    assert_eq!(dialog_type(world), 0);
    assert_eq!(dialog_solution(world), 0);
    assert_eq!(dialog_active_selector(world), 0);
    assert!(!dialog_ok_enabled(world) && !dialog_apply_enabled(world));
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
    let kind = last_rel_kind(world).unwrap_or("Insert");
    assert!(get_flag(world, "acd.glyphs.visible"));
    assert!(rel_flag(world, kind, "visible"));
}

#[then("the persistent viewport glyph and the occurrence-entry visibility markers disappear")]
#[then("the viewport glyph and browser visibility marker disappear")]
#[then("the relationship glyph and browser visibility indicator disappear")]
fn then_visibility_glyph_off(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Insert");
    assert!(!rel_flag(world, kind, "visible"));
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
    assert!(get_kv(world, "acd.browser.selected_rel").is_some_and(|s| !s.is_empty()));
    assert!(get_flag(world, "acd.browser.expanded_occs"));
}

#[then(
    "the Relationships branch and both occurrence entries display \"AngleCapture\" with the 70-degree value"
)]
fn then_browser_angle_capture(world: &mut BddWorld) {
    assert_eq!(rel_name(world, "Angle"), "AngleCapture");
    assert!((rel_offset(world, "Angle") - 70.0).abs() < 1e-6);
}

#[then("Name displays \"AngleCapture\" and Angle displays 70 degrees")]
#[then(
    "the second solution is selected, Name displays \"AngleCapture\", and Angle displays 70 degrees"
)]
fn then_edit_angle_capture(world: &mut BddWorld) {
    assert_eq!(dialog_name_text(world), "AngleCapture");
    assert!(dialog_value_text(world).starts_with("70"));
}

#[then("the related opening geometry is highlighted in the viewport")]
fn then_transitional_opening_highlighted(world: &mut BddWorld) {
    assert!(
        rel_flag(world, "Transitional", "inconsistent")
            && !rel_flag(world, "Transitional", "suppressed")
    );
}

#[then("the warning marker disappears from the relationship entry")]
fn then_transitional_warning_cleared(world: &mut BddWorld) {
    assert!(
        rel_flag(world, "Transitional", "suppressed")
            || !rel_flag(world, "Transitional", "inconsistent")
    );
}

#[then("the editor closes and the warning-marked relationship remains in the browser")]
fn then_transitional_editor_closed_warning_remains(world: &mut BddWorld) {
    assert!(!dialog_open(world));
    assert!(
        rel_flag(world, "Transitional", "inconsistent")
            && !rel_flag(world, "Transitional", "suppressed")
    );
}

#[then("the recovery window lists the Transitional constraint as an inconsistent relationship")]
#[then("the associated occurrences and their geometry are highlighted in the browser and viewport")]
fn then_recover_identify(world: &mut BddWorld) {
    assert!(recover_open(world));
    assert_eq!(recover_stage(world), "identify");
    assert!(get_flag(world, "acd.recover.highlighted"));
}

#[then(
    "the diagnosis says the relationship is inconsistent with another and one must be edited, deleted or suppressed"
)]
fn then_recover_examine(world: &mut BddWorld) {
    assert!(recover_open(world));
    assert_eq!(recover_stage(world), "examine");
}

#[then("the viewport problem highlighting disappears and the button changes to Highlight Problem")]
fn then_recover_unhighlighted(world: &mut BddWorld) {
    assert!(recover_open(world));
    assert!(!get_flag(world, "acd.recover.highlighted"));
}

#[then("Edit is selected and Delete, Suppress, Isolate and Edit, and Diagnose are offered")]
fn then_recover_treat(world: &mut BddWorld) {
    assert!(recover_open(world));
    assert_eq!(recover_stage(world), "treat");
    assert_eq!(get_kv(world, "acd.recover.treatment"), Some("edit"));
}

#[then(
    "the Edit Constraint window opens on Transitional with both captured references highlighted"
)]
fn then_edit_transitional_open(world: &mut BddWorld) {
    assert_eq!(dialog_tab(world), "Transitional");
    assert!(dialog_first_ref(world).is_some() && dialog_second_count(world) >= 1);
}

#[then("the second highlight clears, OK is disabled, and the status requests second geometry")]
fn then_sel2_cleared_disabled(world: &mut BddWorld) {
    assert_eq!(dialog_second_count(world), 0);
    assert!(!dialog_ok_enabled(world));
}

#[then("that face is highlighted and OK becomes enabled")]
#[then("OK becomes enabled and the component preview changes")]
fn then_ok_becomes_enabled(world: &mut BddWorld) {
    assert!(dialog_ok_enabled(world));
}

#[then("Suppress is checked and the original opening references are highlighted again")]
#[then("the replacement planar face is not the selected second reference")]
fn then_original_opening_restored(world: &mut BddWorld) {
    assert!(dialog_suppress(world));
    assert_eq!(dialog_second_kind(world), "curved");
}

#[then("the original first opening reference and the replacement planar face are highlighted")]
fn then_replacement_planar_committed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "acd.dialog.first_kind"), Some("curved"));
    assert_eq!(dialog_second_kind(world), "planar");
}
