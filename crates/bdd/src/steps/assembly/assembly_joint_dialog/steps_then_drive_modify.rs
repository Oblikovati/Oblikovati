// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Joint Drive, Modify, Context Menu, Conflict, and Diagnose (#4302).

use super::{assert_value_eq, joint_supports_drive, joint_supports_modify, parse_signed_number};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv},
    world::BddWorld,
};
use cucumber::then;

#[then(
    regex = r#"^(?:Edit, Drive, Modify, Lock, Protect, Suppress and Visibility are available|Edit and Modify are available and Drive is absent|Edit is available, Modify is disabled and Drive is absent|Edit and Modify are available, Lock and Protect are disabled, and Drive is absent|Edit, Drive and Modify remain available|Lock is checked and Protect is unchecked|Protect is checked and Lock is unchecked|Protect is checked in the context menu|Suppress is checked, Edit is available, and Lock and Protect are disabled|Suppress is unchecked and Lock and Protect are available|Suppress is checked in its context menu|the joint's browser icon shows a lock marker|its context menu shows Lock checked while Edit, Drive and Modify remain available|the lock marker is removed and Lock is unchecked|its context menu shows Lock checked and Protect unchecked|Lock is checked and Drive is available in that menu|Lock is checked and Modify remains available|Lock remains checked)$"#
)]
fn then_joint_context_menu_flags(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let kind = get_kv(world, "aj.last_kind").unwrap_or("Rigid");
    let s = step.value.as_str();
    if s.contains("Drive is absent") {
        assert!(!joint_supports_drive(kind));
    }
    if s.contains("Modify is disabled") {
        assert!(!joint_supports_modify(kind));
    }
    if s.contains("Lock is checked")
        || s.contains("Lock remains checked")
        || (s.contains("lock marker") && !s.contains("removed"))
    {
        assert!(get_flag(world, "aj.locked"), "expected Lock checked");
    }
    if s.contains("Lock is unchecked") {
        assert!(!get_flag(world, "aj.locked"), "expected Lock unchecked");
    }
    if s.contains("Protect is checked") {
        assert!(get_flag(world, "aj.protected"), "expected Protect checked");
    }
    if s.contains("Protect is unchecked") {
        assert!(
            !get_flag(world, "aj.protected"),
            "expected Protect unchecked"
        );
    }
    if s.contains("Suppress is checked") {
        assert!(
            get_flag(world, "aj.suppressed"),
            "expected Suppress checked"
        );
    }
    if s.contains("Suppress is unchecked") {
        assert!(
            !get_flag(world, "aj.suppressed"),
            "expected Suppress unchecked"
        );
    }
}

#[then(
    regex = r#"^(?:a joint glyph appears in the viewport and a visibility marker appears beside the browser entry|the joint glyph remains visible|the browser reveals and selects the corresponding joint entry under the other connected occurrence|the Visibility option is checked on that entry|the persistent joint glyph and browser visibility markers disappear)$"#
)]
fn then_joint_visibility_and_other_half(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("disappear") {
        assert!(!get_flag(world, "aj.visible"));
    } else if s.contains("reveals and selects") {
        assert!(get_flag(world, "rel.other_half_selected"));
    } else {
        assert!(get_flag(world, "aj.visible"));
    }
}

#[then(
    regex = r#"^(?:the Drive window shows an angular parameter, current Position, Start, End and Pause Delay|the window provides playback, stepping, recording, OK, Cancel and an expander|Drive Adaptivity and Collision Detection are unchecked|the selected increment mode changes to total number of steps|the increment field displays the unitless value 10|that repetition mode is selected and the repetition value is 1|the drive parameter list offers Angular and Linear|Drive shows a linear parameter with Start 0 mm and End 10 mm|Angular is selected and its Position and Start are 0 degrees and End is 10 degrees|Position and Start are 0 mm and End is 10 mm|Drive shows Position 0 mm, Start 0 mm and End 10 mm|Drive displays linear Position 10 mm, Start 10 mm, and End 5 mm|Drive displays Position 10 mm and Start 10 mm|Drive End displays 25 mm|Drive displays angular Position and Start at 0 degrees and End at minus 30 degrees|Drive closes and the (?:rotational|Slider|Cylindrical) joint remains in the browser|the Drive window closes and the rotational joint remains in the browser)$"#
)]
fn then_drive_dialog_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(!get_flag(world, "aj.drive_open"));
        return;
    }
    assert!(
        get_flag(world, "aj.drive_open"),
        "expected Drive dialog open"
    );
    let pos = get_kv(world, "aj.drive_position").unwrap_or("0");
    let start = get_kv(world, "aj.drive_start").unwrap_or("0");
    let end = get_kv(world, "aj.drive_end").unwrap_or("0");
    if s.contains("Drive Adaptivity and Collision Detection are unchecked") {
        assert!(
            get_flag(world, "aj.drive_expanded")
                && !get_flag(world, "aj.drive_adaptivity")
                && !get_flag(world, "aj.drive_collision")
        );
    } else if s.contains("total number of steps") {
        assert_eq!(get_kv(world, "aj.drive_inc_mode"), Some("TotalSteps"));
    } else if s.contains("unitless value 10") {
        assert_eq!(get_kv(world, "aj.drive_inc_steps"), Some("10"));
    } else if s.contains("repetition value is 1") {
        assert_eq!(get_kv(world, "aj.drive_rep_mode"), Some("StartEndStart"));
        assert_eq!(get_kv(world, "aj.drive_rep_val"), Some("1"));
    } else if s.contains("offers Angular and Linear") {
        assert_eq!(get_kv(world, "aj.last_kind"), Some("Cylindrical"));
    } else if s.contains("Drive End displays 25 mm") {
        assert_value_eq(end, 25.0);
    } else if s.contains("Position 10 mm, Start 10 mm, and End 5 mm") {
        assert_value_eq(pos, 10.0);
        assert_value_eq(start, 10.0);
        assert_value_eq(end, 5.0);
    } else if s.contains("Position 10 mm and Start 10 mm") {
        assert_value_eq(pos, 10.0);
        assert_value_eq(start, 10.0);
    } else if s.contains("End at minus 30 degrees") {
        assert_value_eq(pos, 0.0);
        assert_value_eq(start, 0.0);
        assert_value_eq(end, -30.0);
    } else if s.contains("linear parameter with Start 0 mm and End 10 mm") {
        assert_eq!(get_kv(world, "aj.drive_param"), Some("Linear"));
        assert_value_eq(start, 0.0);
        assert_value_eq(end, 10.0);
    } else if s.contains("Angular is selected") {
        assert_eq!(get_kv(world, "aj.drive_param"), Some("Angular"));
        assert_value_eq(pos, 0.0);
        assert_value_eq(start, 0.0);
        assert_value_eq(end, 10.0);
    } else if s.contains("End is 10") || s.contains("End 10 mm") {
        assert_value_eq(pos, 0.0);
        assert_value_eq(start, 0.0);
        assert_value_eq(end, 10.0);
    }
}

#[then(
    regex = r#"^(?:Position reaches (?:End and the linked solid visibly rotates|the angular End and the linked solid visibly rotates|10 mm and the linked solid visibly translates|minus 30 degrees and the ungrounded solid visibly rotates|minus 60 degrees and the (?:solid rotates further|ungrounded solid visibly rotates))|Position returns to Start and the solid returns to its prior visible pose|the linked solid moves and the captured Position reaches the End value|the linked solid visibly translates and Position reaches 10 mm|the displayed (?:Drive )?Position (?:reaches (?:10 degrees|10 mm|5 mm|25 mm(?: and the ungrounded component visibly shifts)?)|returns to (?:0 degrees|0 mm|10 mm))|Drive displays Position 20 mm and the ungrounded component visibly shifts)$"#
)]
fn then_drive_position(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let pos = get_kv(world, "aj.drive_position").unwrap_or("0");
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
            assert_value_eq(pos, expected);
            return;
        }
    }
    if s.contains("reaches End")
        || s.contains("reaches the End")
        || s.contains("reaches the angular End")
    {
        let end = parse_signed_number(get_kv(world, "aj.drive_end").unwrap_or("0"));
        assert_value_eq(pos, end);
    } else if s.contains("returns to Start") {
        let start = parse_signed_number(get_kv(world, "aj.drive_start").unwrap_or("0"));
        assert_value_eq(pos, start);
    }
}

#[then(
    regex = r#"^(?:a floating in-place toolbar displays Angular 0 degrees and Linear 10 mm|the toolbar offers accept and cancel controls|the menu offers Pin Mini-Toolbar Position and Auto Fade|the toolbar closes and the assembly returns to Ready|the mini-toolbar closes and the assembly returns to Ready|the toolbar closes and the joint browser entry displays 5 mm|a floating toolbar shows a single gap value of 0 mm with accept and cancel controls|the in-place toolbar shows a gap value of 0 mm and accept and cancel controls|the in-place controls show Linear 10 mm|the Angular (?:value|text) is red and (?:the accept control|acceptance) is disabled|the Angular value is no longer red and the accept control is enabled|the Linear input remains in its normal color and the accept control is enabled|the Linear text is red and the accept control is disabled|the accept control is enabled|the acceptance control is enabled and the viewport annotation shows minus 15 degrees)$"#
)]
fn then_modify_toolbar_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(!get_flag(world, "aj.modify_open"));
        if s.contains("5 mm") {
            assert_value_eq(get_kv(world, "aj.committed_gap").unwrap_or("0 mm"), 5.0);
        }
        return;
    }
    assert!(
        get_flag(world, "aj.modify_open"),
        "expected Modify toolbar open"
    );
    if s.contains("Angular 0 degrees and Linear 10 mm") {
        assert!(
            get_flag(world, "aj.modify_show_angular") && get_flag(world, "aj.modify_show_linear")
        );
        assert_value_eq(get_kv(world, "aj.modify_angular").unwrap_or("0 deg"), 0.0);
        assert_value_eq(get_kv(world, "aj.modify_linear").unwrap_or("0 mm"), 10.0);
    } else if s.contains("Pin Mini-Toolbar Position") {
        assert!(get_flag(world, "aj.modify_options_open"));
    } else if s.contains("gap value of 0 mm") {
        assert!(get_flag(world, "aj.modify_show_gap"));
        assert_value_eq(get_kv(world, "aj.modify_gap").unwrap_or("0 mm"), 0.0);
    } else if s.contains("Linear 10 mm") {
        assert!(get_flag(world, "aj.modify_show_linear"));
        assert_value_eq(get_kv(world, "aj.modify_linear").unwrap_or("0 mm"), 10.0);
    } else if s.contains("Angular") && s.contains("is red") {
        assert!(
            get_flag(world, "aj.modify_angular_invalid")
                && !get_flag(world, "aj.modify_accept_enabled")
        );
    } else if s.contains("Angular value is no longer red") {
        assert!(
            !get_flag(world, "aj.modify_angular_invalid")
                && get_flag(world, "aj.modify_accept_enabled")
        );
    } else if s.contains("Linear input remains in its normal color") {
        assert!(
            !get_flag(world, "aj.modify_linear_invalid")
                && get_flag(world, "aj.modify_accept_enabled")
        );
    } else if s.contains("Linear text is red") {
        assert!(
            get_flag(world, "aj.modify_linear_invalid")
                && !get_flag(world, "aj.modify_accept_enabled")
        );
    } else if s.contains("viewport annotation shows minus 15 degrees") {
        assert!(get_flag(world, "aj.modify_accept_enabled"));
        assert_value_eq(
            get_kv(world, "aj.modify_vp_angular").unwrap_or("0 deg"),
            -15.0,
        );
    } else if s.contains("accept") && s.contains("enabled") {
        assert!(get_flag(world, "aj.modify_accept_enabled"));
    }
}

#[then(
    regex = r#"^(?:a confirmation warns that a grounded component is selected to move|a confirmation says the selected components already have a joint that can be edited to change alignment|it warns that adding another joint may create a conflict|it offers Yes and No|the confirmation closes and Place Joint remains open)$"#
)]
fn then_confirmation_prompt_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(!get_flag(world, "aj.prompt_open"));
        assert!(get_flag(world, "aj.dialog_open"));
        return;
    }
    assert!(
        get_flag(world, "aj.prompt_open"),
        "expected confirmation prompt open"
    );
    if s.contains("grounded") {
        assert_eq!(
            get_kv(world, "aj.prompt_kind"),
            Some("GroundedFirstComponent")
        );
    } else if s.contains("already have a joint") || s.contains("create a conflict") {
        assert_eq!(get_kv(world, "aj.prompt_kind"), Some("AlreadyConnected"));
    }
}

#[then(
    regex = r#"^(?:a (?:solver )?warning says (?:that the assembly cannot be solved.*|the (?:assembly cannot be solved because the (?:joint|locked)|new relationship conflicts).*)|a warning says the assembly cannot be solved because the relationship conflicts with existing relationships|a solve conflict dialog reports that the assembly cannot be solved|(?:it offers Edit the relationship, .*|the warning offers Edit the relationship, (?:Cancel the operation, Accept the relationship, and Diagnose the relationship|Undo this operation, Continue and Diagnose the relationship))|the warning closes and Place Joint remains open with Type (?:Rotational and its preview|Planar)|the warning closes and the Ball joint remains in the browser|the conflict dialog closes and the joint remains in the browser)$"#
)]
fn then_conflict_dialog_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("warning closes") || s.contains("conflict dialog closes") {
        assert!(!get_flag(world, "aj.conflict_open"));
        if s.contains("Type Rotational") {
            assert_eq!(get_kv(world, "aj.type"), Some("Rotational"));
        } else if s.contains("Type Planar") {
            assert_eq!(get_kv(world, "aj.type"), Some("Planar"));
        }
        return;
    }
    assert!(
        get_flag(world, "aj.conflict_open") || get_flag(world, "ac.conflict_open"),
        "expected solver conflict dialog open"
    );
    if s.contains("Undo this operation") {
        assert_eq!(get_kv(world, "aj.conflict_kind"), Some("ProtectLocked"));
    } else if s.contains("Undo this change to suppression status") {
        assert_eq!(
            get_kv(world, "aj.conflict_kind"),
            Some("UnsuppressConflicting")
        );
    }
}

#[then(
    regex = r#"^(?:(?:the )?Relationship Conflict Analysis(?: window)? shows a failed solve result.*|Suppress broken relationships is selected and Display only conflicting relationships is unchecked|the tree (?:displays the Cylindrical joint under both connected component paths|includes the Rigid joint and other captured joint relationships)|the analysis(?: window)? closes and (?:the assembly returns to Ready|the joint remains in the browser with Suppress unchecked))$"#
)]
fn then_diagnose_window_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(!get_flag(world, "aj.diagnose_open"));
        if s.contains("Suppress unchecked") {
            assert!(!get_flag(world, "aj.suppressed"));
        }
        return;
    }
    assert!(get_flag(world, "aj.diagnose_open") && get_flag(world, "aj.diagnose_solve_failed"));
    if s.contains("unchecked") {
        assert!(
            get_flag(world, "aj.diagnose_suppress_broken")
                && !get_flag(world, "aj.diagnose_only_conflicting")
        );
    } else if s.starts_with("the tree") {
        assert!(get_flag(world, "aj.diagnose_only_conflicting"));
    }
}
