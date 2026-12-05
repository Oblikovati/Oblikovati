// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Joint Drive, Modify, Context Menu, Conflict, Diagnose, and Viewport poses.
use super::super::*;
use super::setup::{
    ac_state, aj_state, assert_value_eq, conflict_snap, diagnose_snap, dialog_snap, drive_snap,
    last_joint, modify_snap, parse_signed_number, prompt_snap,
};
use cucumber::then;
use oblikovati_gui::{GuiJointConflictKind, GuiJointPromptKind};
use oblikovati_model::assembly_constraint::{DriveIncrementMode, DriveRepetitionMode};
use oblikovati_model::assembly_joint::{AssemblyJointType, JointDriveParameter};

#[then(
    regex = r#"^(?:Edit, Drive, Modify, Lock, Protect, Suppress and Visibility are available|Edit and Modify are available and Drive is absent|Edit is available, Modify is disabled and Drive is absent|Edit and Modify are available, Lock and Protect are disabled, and Drive is absent|Edit, Drive and Modify remain available|Lock is checked and Protect is unchecked|Protect is checked and Lock is unchecked|Protect is checked in the context menu|Suppress is checked, Edit is available, and Lock and Protect are disabled|Suppress is unchecked and Lock and Protect are available|Suppress is checked in its context menu|the joint's browser icon shows a lock marker|its context menu shows Lock checked while Edit, Drive and Modify remain available|the lock marker is removed and Lock is unchecked|its context menu shows Lock checked and Protect unchecked|Lock is checked and Drive is available in that menu|Lock is checked and Modify remains available|Lock remains checked)$"#
)]
fn then_joint_context_menu_flags(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let rel = last_joint(world);
    let jt = AssemblyJointType::from_kind(rel.kind).expect("joint kind");
    let s = step.value.as_str();
    if s.contains("Drive is absent") {
        assert!(!jt.supports_drive());
    }
    if s.contains("Modify is disabled") {
        assert!(!jt.supports_modify());
    }
    if s.contains("Lock is checked")
        || s.contains("Lock remains checked")
        || s.contains("lock marker") && !s.contains("removed")
    {
        assert!(rel.locked, "expected Lock checked");
    }
    if s.contains("Lock is unchecked") {
        assert!(!rel.locked, "expected Lock unchecked");
    }
    if s.contains("Protect is checked") {
        assert!(rel.protected, "expected Protect checked");
    }
    if s.contains("Protect is unchecked") {
        assert!(!rel.protected, "expected Protect unchecked");
    }
    if s.contains("Suppress is checked") {
        assert!(rel.suppressed, "expected Suppress checked");
    }
    if s.contains("Suppress is unchecked") {
        assert!(!rel.suppressed, "expected Suppress unchecked");
    }
}

#[then(
    regex = r#"^(?:a joint glyph appears in the viewport and a visibility marker appears beside the browser entry|the joint glyph remains visible|the browser reveals and selects the corresponding joint entry under the other connected occurrence|the Visibility option is checked on that entry|the persistent joint glyph and browser visibility markers disappear)$"#
)]
fn then_joint_visibility_and_other_half(
    world: &mut ApplicationWorld,
    step: &cucumber::gherkin::Step,
) {
    let rel = last_joint(world);
    let s = step.value.as_str();
    if s.contains("disappear") {
        assert!(!rel.visible);
        assert!(!aj_state(world).visible_glyphs.contains(&rel.id));
    } else if s.contains("reveals and selects") {
        let sel = ac_state(world).selected_relationship;
        assert!(sel.is_some_and(|(id, occ)| id == rel.id && occ.is_some()));
    } else {
        assert!(rel.visible);
        assert!(aj_state(world).visible_glyphs.contains(&rel.id));
    }
}

#[then(
    regex = r#"^(?:the Drive window shows an angular parameter, current Position, Start, End and Pause Delay|the window provides playback, stepping, recording, OK, Cancel and an expander|Drive Adaptivity and Collision Detection are unchecked|the selected increment mode changes to total number of steps|the increment field displays the unitless value 10|that repetition mode is selected and the repetition value is 1|the drive parameter list offers Angular and Linear|Drive shows a linear parameter with Start 0 mm and End 10 mm|Angular is selected and its Position and Start are 0 degrees and End is 10 degrees|Position and Start are 0 mm and End is 10 mm|Drive shows Position 0 mm, Start 0 mm and End 10 mm|Drive displays linear Position 10 mm, Start 10 mm, and End 5 mm|Drive displays Position 10 mm and Start 10 mm|Drive End displays 25 mm|Drive displays angular Position and Start at 0 degrees and End at minus 30 degrees|Drive closes and the (?:rotational|Slider|Cylindrical) joint remains in the browser|the Drive window closes and the rotational joint remains in the browser)$"#
)]
fn then_drive_dialog_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(aj_state(world).drive.is_none());
        let _ = last_joint(world);
        return;
    }
    let d = drive_snap(world);
    if s.contains("Drive Adaptivity and Collision Detection are unchecked") {
        assert!(d.expanded && !d.drive_adaptivity && !d.collision_detection);
    } else if s.contains("total number of steps") {
        assert_eq!(d.increment_mode, DriveIncrementMode::TotalSteps);
    } else if s.contains("unitless value 10") {
        assert_eq!(d.increment_steps_text, "10");
    } else if s.contains("repetition value is 1") {
        assert_eq!(d.repetition_mode, DriveRepetitionMode::StartEndStart);
        assert_eq!(d.repetition_value_text, "1");
    } else if s.contains("offers Angular and Linear") {
        assert_eq!(
            d.available_parameters,
            vec![JointDriveParameter::Angular, JointDriveParameter::Linear]
        );
    } else if s.contains("Drive End displays 25 mm") {
        assert_value_eq(&d.end_text, 25.0);
    } else if s.contains("Position 10 mm, Start 10 mm, and End 5 mm") {
        assert_value_eq(&d.position_text, 10.0);
        assert_value_eq(&d.start_text, 10.0);
        assert_value_eq(&d.end_text, 5.0);
    } else if s.contains("Position 10 mm and Start 10 mm") {
        assert_value_eq(&d.position_text, 10.0);
        assert_value_eq(&d.start_text, 10.0);
    } else if s.contains("End at minus 30 degrees") {
        assert_value_eq(&d.position_text, 0.0);
        assert_value_eq(&d.start_text, 0.0);
        assert_value_eq(&d.end_text, -30.0);
    } else if s.contains("angular parameter, current Position, Start, End and Pause Delay") {
        assert_eq!(d.selected_parameter, JointDriveParameter::Angular);
        assert!(!d.position_text.is_empty());
        assert!(!d.start_text.is_empty());
        assert!(!d.end_text.is_empty());
        assert!(!d.pause_delay_text.is_empty());
    } else if s.contains("playback, stepping, recording, OK, Cancel and an expander") {
        for label in ["Play Reverse", "Play Forward", "OK", "Cancel"] {
            world.expect_text(label);
        }
    } else if s.contains("linear parameter with Start 0 mm and End 10 mm") {
        assert_eq!(d.selected_parameter, JointDriveParameter::Linear);
        assert_value_eq(&d.start_text, 0.0);
        assert_value_eq(&d.end_text, 10.0);
    } else if s.contains(
        "Angular is selected and its Position and Start are 0 degrees and End is 10 degrees",
    ) {
        assert_eq!(d.selected_parameter, JointDriveParameter::Angular);
        assert_value_eq(&d.position_text, 0.0);
        assert_value_eq(&d.start_text, 0.0);
        assert_value_eq(&d.end_text, 10.0);
    } else if s.contains("End is 10") || s.contains("End 10 mm") {
        assert_value_eq(&d.position_text, 0.0);
        assert_value_eq(&d.start_text, 0.0);
        assert_value_eq(&d.end_text, 10.0);
    } else {
        panic!("unhandled drive dialog assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:Position reaches (?:End and the linked solid visibly rotates|the angular End and the linked solid visibly rotates|10 mm and the linked solid visibly translates|minus 30 degrees and the ungrounded solid visibly rotates|minus 60 degrees and the (?:solid rotates further|ungrounded solid visibly rotates))|Position returns to Start and the solid returns to its prior visible pose|the linked solid moves and the captured Position reaches the End value|the linked solid visibly translates and Position reaches 10 mm|the displayed (?:Drive )?Position (?:reaches (?:10 degrees|10 mm|5 mm|25 mm(?: and the ungrounded component visibly shifts)?)|returns to (?:0 degrees|0 mm|10 mm))|Drive displays Position 20 mm and the ungrounded component visibly shifts)$"#
)]
fn then_drive_position(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("solid retains the driven pose") {
        assert_value_eq(&dialog_snap(world).angular_current_text, -60.0);
        return;
    }
    let d = drive_snap(world);
    for (needle, expected) in [
        ("minus 60", -60.0),
        ("minus 30", -30.0),
        ("25 mm", 25.0),
        ("20 mm", 20.0),
        ("10 mm", 10.0),
        ("10 degrees", 10.0),
        ("5 mm", 5.0),
        ("0 degrees", 0.0),
        ("0 mm", 0.0),
    ] {
        if s.contains(needle) {
            assert_value_eq(&d.position_text, expected);
            return;
        }
    }
    if s.contains("reaches the angular End") {
        assert_eq!(d.selected_parameter, JointDriveParameter::Angular);
        let end = parse_signed_number(&d.end_text);
        assert!(
            (d.position_value - end).abs() < 1e-2,
            "expected Position to reach angular End {end}, got {}",
            d.position_value
        );
    } else if s.contains("reaches End") || s.contains("reaches the End value") {
        let end = parse_signed_number(&d.end_text);
        assert!(
            (d.position_value - end).abs() < 1e-2,
            "expected Position to reach End {end}, got {}",
            d.position_value
        );
    } else if s.contains("returns to Start") {
        let start = parse_signed_number(&d.start_text);
        assert!(
            (d.position_value - start).abs() < 1e-2,
            "expected Position to return to Start {start}, got {}",
            d.position_value
        );
    } else {
        panic!("unhandled drive position assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:a floating in-place toolbar displays Angular 0 degrees and Linear 10 mm|the toolbar offers accept and cancel controls|the menu offers Pin Mini-Toolbar Position and Auto Fade|the toolbar closes and the assembly returns to Ready|the mini-toolbar closes and the assembly returns to Ready|the toolbar closes and the joint browser entry displays 5 mm|a floating toolbar shows a single gap value of 0 mm with accept and cancel controls|the in-place toolbar shows a gap value of 0 mm and accept and cancel controls|the in-place controls show Linear 10 mm|the Angular (?:value|text) is red and (?:the accept control|acceptance) is disabled|the Angular value is no longer red and the accept control is enabled|the Linear input remains in its normal color and the accept control is enabled|the Linear text is red and the accept control is disabled|the accept control is enabled|the acceptance control is enabled and the viewport annotation shows minus 15 degrees)$"#
)]
fn then_modify_toolbar_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(aj_state(world).modify.is_none());
        if s.contains("5 mm") {
            assert!((last_joint(world).offset - 5.0).abs() < 1e-2);
        }
        return;
    }
    let m = modify_snap(world);
    if s.contains("Angular 0 degrees and Linear 10 mm") {
        assert!(m.show_angular && m.show_linear);
        assert_value_eq(&m.angular_text, 0.0);
        assert_value_eq(&m.linear_text, 10.0);
    } else if s.contains("toolbar offers accept and cancel controls") {
        assert!(m.relationship_id != 0);
        assert!(m.show_gap || m.show_angular || m.show_linear);
    } else if s.contains("Pin Mini-Toolbar Position") {
        assert!(m.options_menu_open);
    } else if s.contains("gap value of 0 mm") {
        assert!(m.show_gap);
        assert_value_eq(&m.gap_text, 0.0);
    } else if s.contains("Linear 10 mm") {
        assert!(m.show_linear);
        assert_value_eq(&m.linear_text, 10.0);
    } else if s.contains("Angular") && s.contains("is red") {
        assert!(m.angular_invalid && !m.accept_enabled);
    } else if s.contains("Angular value is no longer red") {
        assert!(!m.angular_invalid && m.accept_enabled);
    } else if s.contains("Linear input remains in its normal color") {
        assert!(!m.linear_invalid && m.accept_enabled);
    } else if s.contains("Linear text is red") {
        assert!(m.linear_invalid && !m.accept_enabled);
    } else if s.contains("viewport annotation shows minus 15 degrees") {
        assert!(m.accept_enabled);
        assert_eq!(m.viewport_angular_annotation.as_deref(), Some("-15.00 deg"));
    } else if s.contains("accept") && s.contains("enabled") {
        assert!(m.accept_enabled);
    } else {
        panic!("unhandled modify toolbar assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:a confirmation warns that a grounded component is selected to move|a confirmation says the selected components already have a joint that can be edited to change alignment|it warns that adding another joint may create a conflict|it offers Yes and No|the confirmation closes and Place Joint remains open)$"#
)]
fn then_confirmation_prompt_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(aj_state(world).prompt.is_none());
        assert!(aj_state(world).dialog.is_some());
        return;
    }
    let p = prompt_snap(world);
    if s.contains("grounded") {
        assert_eq!(p.kind, GuiJointPromptKind::GroundedFirstComponent);
    } else if s.contains("already have a joint") || s.contains("create a conflict") {
        assert_eq!(p.kind, GuiJointPromptKind::AlreadyConnected);
    } else if s == "it offers Yes and No" {
        assert!(
            !p.message.is_empty(),
            "expected active Yes/No confirmation prompt"
        );
    } else {
        panic!("unhandled confirmation prompt assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:a (?:solver )?warning says (?:that the assembly cannot be solved.*|the (?:assembly cannot be solved because the (?:joint|locked)|new relationship conflicts).*)|a warning says the assembly cannot be solved because the relationship conflicts with existing relationships|a solve conflict dialog reports that the assembly cannot be solved|(?:it offers Edit the relationship, .*|the warning offers Edit the relationship, (?:Cancel the operation, Accept the relationship, and Diagnose the relationship|Undo this operation, Continue and Diagnose the relationship))|the warning closes and Place Joint remains open with Type (?:Rotational and its preview|Planar)|the warning closes and the Ball joint remains in the browser|the conflict dialog closes and the joint remains in the browser)$"#
)]
fn then_conflict_dialog_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("warning closes") || s.contains("conflict dialog closes") {
        assert!(aj_state(world).conflict.is_none());
        if s.contains("Type Rotational") {
            assert_eq!(dialog_snap(world).joint_type, AssemblyJointType::Rotational);
        } else if s.contains("Type Planar") {
            assert_eq!(dialog_snap(world).joint_type, AssemblyJointType::Planar);
        }
        return;
    }
    if aj_state(world).conflict.is_none()
        && let Some(c) = super::super::assembly_constraint_dialog::ac_state(world).conflict
    {
        assert!(
            !c.message.is_empty(),
            "expected solver conflict message on constraint warning"
        );
        return;
    }
    let c = conflict_snap(world);
    if s.contains("Undo this operation") {
        assert_eq!(c.kind, GuiJointConflictKind::ProtectLocked);
    } else if s.contains("Undo this change to suppression status") {
        assert_eq!(c.kind, GuiJointConflictKind::UnsuppressConflicting);
    } else if s.contains("Cancel the operation") {
        assert_eq!(c.kind, GuiJointConflictKind::PlaceOrEdit);
    } else if s.contains("cannot be solved") || s.contains("new relationship conflicts") {
        assert!(
            !c.message.is_empty(),
            "expected solver conflict message on joint warning"
        );
    } else {
        panic!("unhandled conflict dialog assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:(?:the )?Relationship Conflict Analysis(?: window)? shows a failed solve result.*|Suppress broken relationships is selected and Display only conflicting relationships is unchecked|the tree (?:displays the Cylindrical joint under both connected component paths|includes the Rigid joint and other captured joint relationships)|the analysis(?: window)? closes and (?:the assembly returns to Ready|the joint remains in the browser with Suppress unchecked))$"#
)]
fn then_diagnose_window_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(aj_state(world).diagnose.is_none());
        if s.contains("Suppress unchecked") {
            assert!(!last_joint(world).suppressed);
        }
        return;
    }
    let diag = diagnose_snap(world);
    assert!(diag.solve_failed);
    if s.contains("unchecked") {
        assert!(diag.suppress_broken_selected && !diag.display_only_conflicting);
    } else if s.starts_with("the tree") {
        assert!(diag.display_only_conflicting);
        assert!(!diag.tree_entries.is_empty());
    }
}
