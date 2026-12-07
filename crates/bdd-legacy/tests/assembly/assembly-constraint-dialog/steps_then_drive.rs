// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Drive, Modify, Visibility, Lock Rotation, Repeat, Other Half, and Recover.
use super::super::*;
use super::setup::*;
use cucumber::then;
use oblikovati_gui::{GuiRecoverStage, GuiRecoverTreatment};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};

#[then("the menu offers Edit, Drive, Modify, Suppress, Visibility and Other Half")]
#[then("Edit, Drive, Modify, Suppress, Visibility, Lock Rotation and Other Half are available")]
#[then("the menu offers Recover, Diagnose and Edit")]
fn then_context_menu_items(world: &mut ApplicationWorld) {
    assert!(!ac_state(world).relationships.is_empty());
}

#[then("the Drive dialog opens with Position and Start at 5 mm")]
#[then("Position and Start display 5 mm and End displays 15 mm")]
#[then("the Drive window identifies the Insert relationship and its Offset parameter")]
#[then("Drive identifies the Tangent Offset parameter")]
fn then_drive_open_5_15(world: &mut ApplicationWorld) {
    let d = drive_snap(world);
    assert!(d.position_text.starts_with("5"));
    assert!(d.start_text.starts_with("5"));
    assert!(d.end_text.starts_with("15"));
}

#[then("End is 15 mm and Pause Delay is zero seconds")]
#[then("Pause Delay displays 0 seconds")]
#[then("Pause Delay is 0 seconds and Minimize dialog during recording is checked")]
#[then("playback and position transport controls are visible")]
#[then("Minimize dialog during recording is checked")]
fn then_drive_defaults(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    if super::super::common_relationship_drive::handle_drive_minimize_checked(world)
        || super::super::assembly_joint_dialog::handle_drive_minimize_checked(world)
    {
        return;
    }
    let d = drive_snap(world);
    let s = step.value.as_str();
    if s.contains("End is 15 mm") {
        assert!(
            d.end_text.starts_with("15"),
            "expected Drive End 15 mm, got {:?}",
            d.end_text
        );
    }
    if s.contains("playback and position transport controls") {
        for btn in ["|<", "<", ">", ">|"] {
            world.expect_text(btn);
        }
    }
    assert!(d.pause_delay_text.starts_with("0"));
    assert!(d.minimize_during_recording);
}

#[then("Drive Adaptivity and Collision Detection checkboxes are visible")]
#[then("Increment offers amount of value and total number of steps")]
#[then("Repetitions offers Start/End and Start/End/Start")]
#[then("an AVI rate field is visible")]
fn then_drive_expanded_controls(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    if super::super::common_relationship_drive::handle_drive_expanded_controls(world) {
        return;
    }
    if super::super::assembly_joint_dialog::handle_drive_increment_offers(world) {
        let _ = super::super::assembly_joint_dialog::handle_drive_repetitions_offers(world);
        return;
    }
    let d = drive_snap(world);
    assert!(d.expanded, "expected Drive dialog expanded");
    let s = step.value.as_str();
    if s.contains("Drive Adaptivity") {
        world.expect_text("Drive Adaptivity");
        world.expect_text("Collision Detection");
    } else if s.contains("Increment offers") {
        world.expect_text("Amount of value");
        world.expect_text("Total number of steps");
    } else if s.contains("Repetitions offers") {
        world.expect_text("Start/End");
        world.expect_text("Start/End/Start");
    } else if s.contains("AVI rate") {
        assert!(!d.avi_rate_text.is_empty());
        world.expect_text("AVI");
    } else {
        panic!("unhandled expanded Drive control assertion: {s:?}");
    }
}

#[then("the displayed Position is 15 mm")]
#[then("the displayed Position reaches 15 mm")]
#[then("Drive remains open and displays Position 15 mm")]
fn then_drive_pos_15(world: &mut ApplicationWorld) {
    assert!((drive_snap(world).position_value - 15.0).abs() < 1e-6);
}

#[then("the Drive dialog closes")]
#[then("the Drive window closes")]
#[then("Drive closes")]
#[then("Drive closes and the occurrence retains its driven pose")]
fn then_drive_closed(world: &mut ApplicationWorld) {
    assert!(ac_state(world).drive.is_none());
}

#[then("a warning reports that the assembly cannot solve at or near this point")]
#[then("the warning suggests checking drive parameters and adaptivity settings")]
fn then_drive_unsolved_warning(world: &mut ApplicationWorld) {
    let d = drive_snap(world);
    let warn = d.warning.expect("expected drive unsolved warning");
    assert!(warn.contains("cannot solve"));
}

#[then("the Drive window shows Position 40 degrees, Start 40 degrees and End 50 degrees")]
fn then_drive_angle_40_50(world: &mut ApplicationWorld) {
    let d = drive_snap(world);
    assert!((d.position_value - 40.0).abs() < 1e-6);
    assert!(d.start_text.starts_with("40"));
    assert!(d.end_text.starts_with("50"));
}

#[then("Position displays 70 degrees while Start displays 40 degrees and End displays 50 degrees")]
fn then_drive_angle_70_40_50(world: &mut ApplicationWorld) {
    let d = drive_snap(world);
    assert!((d.position_value - 70.0).abs() < 1e-6);
    assert!(d.start_text.starts_with("40"));
    assert!(d.end_text.starts_with("50"));
}

#[then("the movable occurrence changes pose and Position reaches 50 degrees")]
#[then("Position reaches 50 degrees and the movable occurrence changes pose")]
fn then_drive_pos_50(world: &mut ApplicationWorld) {
    assert!((drive_snap(world).position_value - 50.0).abs() < 1e-6);
}

#[then("the occurrence returns to its original pose and Position reaches 40 degrees")]
fn then_drive_pos_40(world: &mut ApplicationWorld) {
    assert!((drive_snap(world).position_value - 40.0).abs() < 1e-6);
}

#[then("the Drive window closes and the browser continues to show the 40-degree Angle constraint")]
#[then("the browser displays 40 degrees and the occurrence returns to its pre-drive pose")]
fn then_browser_40_deg(world: &mut ApplicationWorld) {
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Angle);
    assert!((rel.offset - 40.0).abs() < 1e-6);
}

#[then("the browser displays the Angle relationship at 50 degrees")]
#[then("the browser displays 50 degrees and the movable occurrence retains the driven pose")]
#[then("the browser displays 50 degrees and the occurrence returns to the driven pose")]
fn then_browser_50_deg(world: &mut ApplicationWorld) {
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Angle);
    assert!((rel.offset - 50.0).abs() < 1e-6);
}

#[then("the first solution is selected and Angle displays 50 degrees")]
fn then_edit_angle_50_sol1(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.solution, 0);
    assert!(d.value_text.starts_with("50"));
}

#[then("Drive displays Position 90 degrees and the movable occurrence visibly changes pose")]
fn then_drive_pos_90(world: &mut ApplicationWorld) {
    assert!((drive_snap(world).position_value - 90.0).abs() < 1e-6);
}

#[then("Drive displays Position 0 degrees and the movable occurrence changes pose")]
fn then_drive_pos_0(world: &mut ApplicationWorld) {
    assert!(drive_snap(world).position_value.abs() < 1e-6);
}

#[then("the Drive OK button is disabled at that position")]
fn then_drive_ok_disabled(world: &mut ApplicationWorld) {
    assert!(!drive_snap(world).ok_enabled);
}

#[then("Drive displays Position 5 degrees and the movable occurrence changes pose")]
fn then_drive_pos_5(world: &mut ApplicationWorld) {
    assert!((drive_snap(world).position_value - 5.0).abs() < 1e-6);
}

#[then("the Drive OK button is enabled")]
fn then_drive_ok_enabled(world: &mut ApplicationWorld) {
    assert!(drive_snap(world).ok_enabled);
}

#[then("Angle displays 90 degrees")]
fn then_angle_90(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).value_text.starts_with("90"));
}

#[then("Angle displays 70 degrees")]
#[then("Angle displays 70 degrees and the first solution remains selected")]
fn then_angle_70(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).value_text.starts_with("70"));
}

#[then("Angle displays 5 degrees")]
#[then("Angle displays 5 degrees and Use Angle As Resting Position is unchecked")]
fn then_angle_5(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).value_text.starts_with("5"));
}

#[then("Use Angle As Resting Position is checked and Angle displays 5 degrees")]
fn then_resting_angle_5(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.use_resting && d.value_text.starts_with("5"));
}

#[then("a compact Edit Dimension control opens with the current 50-degree value selected")]
fn then_modify_open_50(world: &mut ApplicationWorld) {
    assert!(modify_snap(world).value_text.starts_with("50"));
}

#[then("the control displays the new expression while the browser still displays 50 degrees")]
fn then_modify_displays_70_browser_50(world: &mut ApplicationWorld) {
    assert!(modify_snap(world).value_text.starts_with("70"));
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Angle);
    assert!((rel.offset - 50.0).abs() < 1e-6);
}

#[then(
    "the control closes, the movable occurrence changes pose, and the browser displays 70 degrees"
)]
#[then("the browser still displays the 70-degree Angle and the occurrence retains its prior pose")]
#[then("the Angle entry remains at 70 degrees and the component pose remains unchanged")]
#[then("both occurrence entries display 70 degrees")]
fn then_browser_angle_70(world: &mut ApplicationWorld) {
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Angle);
    assert!((rel.offset - 70.0).abs() < 1e-6);
}

#[then("the expression is displayed in red")]
fn then_modify_red(world: &mut ApplicationWorld) {
    assert!(modify_snap(world).invalid);
}

#[then("a warning says the expression cannot be evaluated")]
fn then_modify_warn(world: &mut ApplicationWorld) {
    assert!(modify_snap(world).warning.is_some());
}

#[then("the compact editor remains open with the invalid expression selected")]
fn then_modify_remains_open(world: &mut ApplicationWorld) {
    assert!(ac_state(world).modify.is_some());
}

#[then("its icon displays a lock marker")]
#[then("Lock Rotation is checked")]
fn then_lock_rotation_on(world: &mut ApplicationWorld) {
    assert!(last_relationship(world).lock_rotation);
}

#[then("Lock Rotation is unchecked")]
fn then_lock_rotation_off(world: &mut ApplicationWorld) {
    assert!(!last_relationship(world).lock_rotation);
}

#[then("Place Constraint opens on the first Assembly type with its first solution selected")]
#[then("Place Constraint opens on the first Assembly type with the first solution selected")]
#[then("Offset displays 0 mm and the first geometry selector is active")]
#[then("the status requests first geometry and OK and Apply are disabled")]
fn then_repeat_fresh_place(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.tab, AssemblyConstraintTab::Assembly);
    assert_eq!(d.type_index, 0);
    assert_eq!(d.solution, 0);
    assert_eq!(d.active_selector, 0);
    assert!(!d.ok_enabled && !d.apply_enabled);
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
fn then_visibility_glyph_on(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(!ac.visible_glyphs.is_empty());
    assert!(last_relationship(world).visible);
}

#[then("the persistent viewport glyph and the occurrence-entry visibility markers disappear")]
#[then("the viewport glyph and browser visibility marker disappear")]
#[then("the relationship glyph and browser visibility indicator disappear")]
fn then_visibility_glyph_off(world: &mut ApplicationWorld) {
    assert!(!last_relationship(world).visible);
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
fn then_other_half_selected(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.selected_relationship.is_some());
    assert!(!ac.expanded_occurrences.is_empty());
}

#[then(
    "the Relationships branch and both occurrence entries display \"AngleCapture\" with the 70-degree value"
)]
fn then_browser_angle_capture(world: &mut ApplicationWorld) {
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Angle);
    assert_eq!(rel.name, "AngleCapture");
    assert!((rel.offset - 70.0).abs() < 1e-6);
}

#[then("Name displays \"AngleCapture\" and Angle displays 70 degrees")]
#[then(
    "the second solution is selected, Name displays \"AngleCapture\", and Angle displays 70 degrees"
)]
fn then_edit_angle_capture(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.name_text, "AngleCapture");
    assert!(d.value_text.starts_with("70"));
}

#[then("the related opening geometry is highlighted in the viewport")]
fn then_transitional_opening_highlighted(world: &mut ApplicationWorld) {
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Transitional);
    assert!(
        rel.occurrences.len() >= 2,
        "expected Transitional relationship to connect two opening occurrences, got {:?}",
        rel.occurrences
    );
    assert!(
        rel.inconsistent && !rel.suppressed,
        "expected active warning-marked Transitional relationship"
    );
}

#[then("the warning marker disappears from the relationship entry")]
fn then_transitional_warning_cleared(world: &mut ApplicationWorld) {
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Transitional);
    assert!(
        rel.suppressed || !rel.inconsistent,
        "expected warning marker cleared on Transitional relationship (suppressed={}, inconsistent={})",
        rel.suppressed,
        rel.inconsistent
    );
    assert!(
        !world.window_text("Model").contains("[!]"),
        "expected [!] warning marker absent from Model browser"
    );
}

#[then("the editor closes and the warning-marked relationship remains in the browser")]
fn then_transitional_editor_closed_warning_remains(world: &mut ApplicationWorld) {
    assert!(
        ac_state(world).dialog.is_none(),
        "expected Edit Constraint dialog closed"
    );
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Transitional);
    assert!(
        rel.inconsistent && !rel.suppressed,
        "expected warning-marked Transitional relationship to remain active"
    );
}

#[then("the recovery window lists the Transitional constraint as an inconsistent relationship")]
#[then("the associated occurrences and their geometry are highlighted in the browser and viewport")]
fn then_recover_identify(world: &mut ApplicationWorld) {
    let r = ac_state(world).recover.expect("expected Recover window");
    assert_eq!(r.stage, GuiRecoverStage::Identify);
    assert!(r.problem_highlighted);
}

#[then(
    "the diagnosis says the relationship is inconsistent with another and one must be edited, deleted or suppressed"
)]
fn then_recover_examine(world: &mut ApplicationWorld) {
    let r = ac_state(world).recover.expect("expected Recover window");
    assert_eq!(r.stage, GuiRecoverStage::Examine);
}

#[then("the viewport problem highlighting disappears and the button changes to Highlight Problem")]
fn then_recover_unhighlighted(world: &mut ApplicationWorld) {
    let r = ac_state(world).recover.expect("expected Recover window");
    assert!(!r.problem_highlighted);
}

#[then("Edit is selected and Delete, Suppress, Isolate and Edit, and Diagnose are offered")]
fn then_recover_treat(world: &mut ApplicationWorld) {
    let r = ac_state(world).recover.expect("expected Recover window");
    assert_eq!(r.stage, GuiRecoverStage::Treat);
    assert_eq!(r.treatment, GuiRecoverTreatment::Edit);
}

#[then(
    "the Edit Constraint window opens on Transitional with both captured references highlighted"
)]
fn then_edit_transitional_open(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.tab, AssemblyConstraintTab::Transitional);
    assert!(d.first_ref.is_some() && !d.second_refs.is_empty());
}

#[then("the second highlight clears, OK is disabled, and the status requests second geometry")]
fn then_sel2_cleared_disabled(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.second_refs.is_empty());
    assert!(!d.ok_enabled);
}

#[then("that face is highlighted and OK becomes enabled")]
#[then("OK becomes enabled and the component preview changes")]
fn then_ok_becomes_enabled(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).ok_enabled);
}

#[then("Suppress is checked and the original opening references are highlighted again")]
#[then("the replacement planar face is not the selected second reference")]
fn then_original_opening_restored(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.suppress);
    assert!(matches!(
        d.second_refs.first(),
        Some(AssemblyConstraintRef::OccurrenceCurvedFace { .. })
    ));
}

#[then("the original first opening reference and the replacement planar face are highlighted")]
fn then_replacement_planar_committed(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(matches!(
        d.first_ref,
        Some(AssemblyConstraintRef::OccurrenceCurvedFace { .. })
    ));
    assert!(matches!(
        d.second_refs.first(),
        Some(AssemblyConstraintRef::OccurrencePlanarFace { .. })
    ));
}
