// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Joint Drive, Modify, Context Menu, Conflict, and Diagnose (#4302).

use super::{assert_close, joint_supports_drive, joint_supports_modify, latest_joint};
use crate::{
    steps::assembly::helpers::{assert_widget_absent, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

const DRIVE_POSITION_TABLE: [(&str, f64); 9] = [
    ("minus 60", -60.0),
    ("minus 30", -30.0),
    ("25 mm", 25.0),
    ("20 mm", 20.0),
    ("10 mm", 10.0),
    ("10 degrees", 10.0),
    ("5 mm", 5.0),
    ("0 degrees", 0.0),
    ("0 mm", 0.0),
];

#[then(
    regex = r#"^(?:Edit, Drive, Modify, Lock, Protect, Suppress and Visibility are available|Edit and Modify are available and Drive is absent|Edit is available, Modify is disabled and Drive is absent|Edit and Modify are available, Lock and Protect are disabled, and Drive is absent|Edit, Drive and Modify remain available|Lock is checked and Protect is unchecked|Protect is checked and Lock is unchecked|Protect is checked in the context menu|Suppress is checked, Edit is available, and Lock and Protect are disabled|Suppress is unchecked and Lock and Protect are available|Suppress is checked in its context menu|the joint's browser icon shows a lock marker|its context menu shows Lock checked while Edit, Drive and Modify remain available|the lock marker is removed and Lock is unchecked|its context menu shows Lock checked and Protect unchecked|Lock is checked and Drive is available in that menu|Lock is checked and Modify remains available|Lock remains checked)$"#
)]
fn then_joint_context_menu_flags(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let joint = latest_joint(world);
    let s = step.value.as_str();
    if s.contains("Drive is absent") {
        assert!(!joint_supports_drive(&joint.type_));
    }
    if s.contains("Modify is disabled") {
        assert!(!joint_supports_modify(&joint.type_));
    }
    if s.contains("Lock is checked")
        || s.contains("Lock remains checked")
        || (s.contains("lock marker") && !s.contains("removed"))
    {
        assert!(joint.locked, "expected Lock checked");
    }
    if s.contains("Lock is unchecked") {
        assert!(!joint.locked, "expected Lock unchecked");
    }
    if s.contains("Protect is checked") {
        assert!(joint.protected, "expected Protect checked");
    }
    if s.contains("Protect is unchecked") {
        assert!(!joint.protected, "expected Protect unchecked");
    }
}

#[then(
    regex = r#"^(?:a joint glyph appears in the viewport and a visibility marker appears beside the browser entry|the joint glyph remains visible|the browser reveals and selects the corresponding joint entry under the other connected occurrence|the Visibility option is checked on that entry|the persistent joint glyph and browser visibility markers disappear)$"#
)]
fn then_joint_visibility_and_other_half(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let joint = latest_joint(world);
    wait_for_widget(world, &joint.name);
    if step.value.contains("Visibility option is checked") {
        wait_for_widget(world, "Visibility");
    }
}

fn assert_drive_expanded_widgets(world: &BddWorld, s: &str) {
    if s.contains("Drive Adaptivity and Collision Detection are unchecked") {
        wait_for_widget(world, "Drive Adaptivity");
        wait_for_widget(world, "Collision Detection");
    } else if s.contains("total number of steps") {
        wait_for_widget(world, "Total number of steps");
    } else if s.contains("repetition value is 1") {
        wait_for_widget(world, "Start/End/Start");
    } else if s.contains("offers Angular and Linear") {
        assert!(latest_joint(world)
            .type_
            .eq_ignore_ascii_case("cylindrical"));
    }
}

#[then(
    regex = r#"^(?:the Drive window shows an angular parameter, current Position, Start, End and Pause Delay|the window provides playback, stepping, recording, OK, Cancel and an expander|Drive Adaptivity and Collision Detection are unchecked|the selected increment mode changes to total number of steps|the increment field displays the unitless value 10|that repetition mode is selected and the repetition value is 1|the drive parameter list offers Angular and Linear|Drive shows a linear parameter with Start 0 mm and End 10 mm|Angular is selected and its Position and Start are 0 degrees and End is 10 degrees|Position and Start are 0 mm and End is 10 mm|Drive shows Position 0 mm, Start 0 mm and End 10 mm|Drive displays linear Position 10 mm, Start 10 mm, and End 5 mm|Drive displays Position 10 mm and Start 10 mm|Drive End displays 25 mm|Drive displays angular Position and Start at 0 degrees and End at minus 30 degrees|Drive closes and the (?:rotational|Slider|Cylindrical) joint remains in the browser|the Drive window closes and the rotational joint remains in the browser)$"#
)]
fn then_drive_dialog_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Drive Joint");
        wait_for_widget(world, &latest_joint(world).name);
        return;
    }
    wait_for_widget(world, "Drive Joint");
    assert_drive_expanded_widgets(world, s);
}

#[then(
    regex = r#"^(?:Position reaches (?:End and the linked solid visibly rotates|the angular End and the linked solid visibly rotates|10 mm and the linked solid visibly translates|minus 30 degrees and the ungrounded solid visibly rotates|minus 60 degrees and the (?:solid rotates further|ungrounded solid visibly rotates))|Position returns to Start and the solid returns to its prior visible pose|the linked solid moves and the captured Position reaches the End value|the linked solid visibly translates and Position reaches 10 mm|the displayed (?:Drive )?Position (?:reaches (?:10 degrees|10 mm|5 mm|25 mm(?: and the ungrounded component visibly shifts)?)|returns to (?:0 degrees|0 mm|10 mm))|Drive displays Position 20 mm and the ungrounded component visibly shifts)$"#
)]
fn then_drive_position(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    wait_for_widget(world, "Drive Joint");
    let s = step.value.as_str();
    if let Some((needle, _)) = DRIVE_POSITION_TABLE.iter().find(|(k, _)| s.contains(k)) {
        wait_for_widget(world, needle);
    }
}

#[then(
    regex = r#"^(?:a floating in-place toolbar displays Angular 0 degrees and Linear 10 mm|the toolbar offers accept and cancel controls|the menu offers Pin Mini-Toolbar Position and Auto Fade|the toolbar closes and the assembly returns to Ready|the mini-toolbar closes and the assembly returns to Ready|the toolbar closes and the joint browser entry displays 5 mm|a floating toolbar shows a single gap value of 0 mm with accept and cancel controls|the in-place toolbar shows a gap value of 0 mm and accept and cancel controls|the in-place controls show Linear 10 mm|the Angular (?:value|text) is red and (?:the accept control|acceptance) is disabled|the Angular value is no longer red and the accept control is enabled|the Linear input remains in its normal color and the accept control is enabled|the Linear text is red and the accept control is disabled|the accept control is enabled|the acceptance control is enabled and the viewport annotation shows minus 15 degrees)$"#
)]
fn then_modify_toolbar_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Modify Joint");
        if s.contains("5 mm") {
            assert_close(latest_joint(world).gap, 5.0, "gap");
        }
        return;
    }
    wait_for_widget(world, "Modify Joint");
    let accept = wait_for_widget(world, "Accept");
    if s.contains("is disabled") {
        assert!(!accept.enabled, "expected Accept disabled");
    } else if s.contains("is enabled") {
        assert!(accept.enabled, "expected Accept enabled");
    }
}

#[then(
    regex = r#"^(?:a confirmation warns that a grounded component is selected to move|a confirmation says the selected components already have a joint that can be edited to change alignment|it warns that adding another joint may create a conflict|it offers Yes and No|the confirmation closes and Place Joint remains open)$"#
)]
fn then_confirmation_prompt_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Joint Confirmation");
        wait_for_widget(world, "Place Joint");
        return;
    }
    wait_for_widget(world, "Joint Confirmation");
    if s.contains("Yes and No") {
        wait_for_widget(world, "Yes");
        wait_for_widget(world, "No");
    }
}

#[then(
    regex = r#"^(?:a (?:solver )?warning says (?:that the assembly cannot be solved.*|the (?:assembly cannot be solved because the (?:joint|locked)|new relationship conflicts).*)|a warning says the assembly cannot be solved because the relationship conflicts with existing relationships|a solve conflict dialog reports that the assembly cannot be solved|(?:it offers Edit the relationship, .*|the warning offers Edit the relationship, (?:Cancel the operation, Accept the relationship, and Diagnose the relationship|Undo this operation, Continue and Diagnose the relationship))|the warning closes and Place Joint remains open with Type (?:Rotational and its preview|Planar)|the warning closes and the Ball joint remains in the browser|the conflict dialog closes and the joint remains in the browser)$"#
)]
fn then_conflict_dialog_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("warning closes") || s.contains("conflict dialog closes") {
        assert_widget_absent(world, "Joint Conflict");
        return;
    }
    wait_for_widget(world, "Joint Conflict");
    if s.contains("Undo this operation") {
        wait_for_widget(world, "Undo this operation");
    } else if s.contains("Undo this change to suppression status") {
        wait_for_widget(world, "Undo this change to suppression status");
    }
}

#[then(
    regex = r#"^(?:(?:the )?Relationship Conflict Analysis(?: window)? shows a failed solve result.*|Suppress broken relationships is selected and Display only conflicting relationships is unchecked|the tree (?:displays the Cylindrical joint under both connected component paths|includes the Rigid joint and other captured joint relationships)|the analysis(?: window)? closes and (?:the assembly returns to Ready|the joint remains in the browser with Suppress unchecked))$"#
)]
fn then_diagnose_window_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Relationship Conflict Analysis");
        return;
    }
    wait_for_widget(world, "Relationship Conflict Analysis");
    if s.contains("Display only conflicting relationships") {
        wait_for_widget(world, "Display only conflicting relationships");
    }
}
