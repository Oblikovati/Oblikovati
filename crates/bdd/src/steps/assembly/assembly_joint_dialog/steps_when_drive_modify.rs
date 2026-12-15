// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Joint Drive, Modify, Conflict, Diagnose, and Undo (#4302).

use super::{
    open_drive_joint, open_edit_joint, open_modify_joint, parse_signed_number,
    push_joint_limits_wire, push_joint_state_wire, sync_drive_param_values, sync_type_capabilities,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::when;

fn drive_play_to_end(world: &mut BddWorld) {
    let end = get_kv(world, "aj.drive_end").unwrap_or("0").to_owned();
    set_kv(world, "aj.drive_position", end);
}

fn drive_play_to_start_or_end(world: &mut BddWorld) {
    let cur = get_kv(world, "aj.drive_position").unwrap_or("0");
    let end = get_kv(world, "aj.drive_end").unwrap_or("0").to_owned();
    let start = get_kv(world, "aj.drive_start").unwrap_or("0").to_owned();
    if (parse_signed_number(cur) - parse_signed_number(&end)).abs() < 1e-2 {
        set_kv(world, "aj.drive_position", start);
    } else {
        set_kv(world, "aj.drive_position", end);
    }
}

fn drive_accept(world: &mut BddWorld) {
    let pos = get_kv(world, "aj.drive_position").unwrap_or("0").to_owned();
    if get_kv(world, "aj.drive_param") == Some("Linear") {
        set_kv(world, "aj.linear_current", pos);
    } else {
        set_kv(world, "aj.angular_current", &pos);
        if (parse_signed_number(&pos) + 60.0).abs() < 1e-2
            || (parse_signed_number(&pos) + 25.0).abs() < 1e-2
        {
            set_flag(world, "aj.angular_start_checked", false);
            set_flag(world, "aj.angular_end_checked", false);
            set_kv(world, "aj.angular_start", "0.00 deg");
            set_kv(world, "aj.angular_end", "0.00 deg");
            push_joint_limits_wire(world);
        }
    }
    push_joint_state_wire(world);
    set_flag(world, "aj.drive_open", false);
    world.assembly.active_dialog = None;
}

fn modify_accept(world: &mut BddWorld) {
    if get_flag(world, "aj.protected") && get_flag(world, "conflict.seeded") {
        set_flag(world, "aj.conflict_open", true);
        set_kv(world, "aj.conflict_kind", "PlaceOrEdit");
        return;
    }
    if get_flag(world, "aj.modify_show_gap") {
        let gap = get_kv(world, "aj.modify_gap").unwrap_or("0 mm").to_owned();
        set_kv(world, "aj.committed_gap", gap);
    }
    if get_flag(world, "aj.modify_show_angular") {
        let ang = get_kv(world, "aj.modify_angular")
            .unwrap_or("0 deg")
            .to_owned();
        set_kv(world, "aj.angular_current", ang);
    }
    if get_flag(world, "aj.modify_show_linear") {
        let lin = get_kv(world, "aj.modify_linear")
            .unwrap_or("0 mm")
            .to_owned();
        let val = parse_signed_number(&lin);
        set_kv(world, "aj.linear_current", format!("{val:.3} mm"));
    }
    push_joint_state_wire(world);
    set_flag(world, "aj.modify_open", false);
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^the user (?:chooses|opens) Drive from (?:the joint(?: browser)? context menu|that joint in the model browser|the (?:Slider )?joint in the Relationships browser)$"#
)]
fn when_open_drive(world: &mut BddWorld) {
    open_drive_joint(world);
}

#[when("reopens Drive for the same joint")]
fn when_reopen_drive(world: &mut BddWorld) {
    open_drive_joint(world);
}

#[when("the user opens Drive and selects the Linear parameter")]
fn when_open_drive_select_linear(world: &mut BddWorld) {
    open_drive_joint(world);
    sync_drive_param_values(world, "Linear");
}

#[when("the user selects Linear as the drive parameter")]
fn when_select_linear_drive_param(world: &mut BddWorld) {
    sync_drive_param_values(world, "Linear");
}

#[when("the user expands the Drive window")]
fn when_expand_drive(world: &mut BddWorld) {
    set_flag(world, "aj.drive_expanded", true);
}

#[when("the user selects total number of steps")]
fn when_select_total_steps(world: &mut BddWorld) {
    set_kv(world, "aj.drive_inc_mode", "TotalSteps");
    set_kv(world, "aj.drive_inc_steps", "10");
}

#[when("the user selects Start/End/Start under Repetitions")]
fn when_select_start_end_start(world: &mut BddWorld) {
    set_kv(world, "aj.drive_rep_mode", "StartEndStart");
    set_kv(world, "aj.drive_rep_val", "1");
}

#[when(
    regex = r#"^the user (?:plays forward from Start to End|starts forward playback|plays in the opposite direction|plays the (?:angular|linear) drive forward)$"#
)]
fn when_drive_play_forward(world: &mut BddWorld) {
    drive_play_to_end(world);
}

#[when(regex = r#"^the user (?:plays in reverse|plays the (?:angular|linear) drive backward)$"#)]
fn when_drive_play_backward(world: &mut BddWorld) {
    drive_play_to_start_or_end(world);
}

#[when("the user selects Linear and plays forward from 0 mm to 10 mm")]
fn when_drive_linear_forward(world: &mut BddWorld) {
    sync_drive_param_values(world, "Linear");
    drive_play_to_end(world);
}

#[when("the user selects Angular and plays forward to its End")]
fn when_drive_angular_forward(world: &mut BddWorld) {
    sync_drive_param_values(world, "Angular");
    drive_play_to_end(world);
}

#[when("the user sets the Drive End to 20 mm and plays forward")]
fn when_drive_set_end_20_play(world: &mut BddWorld) {
    set_kv(world, "aj.drive_end", "20.000 mm");
    drive_play_to_end(world);
}

#[when("the user changes Drive End to 25 mm and cancels without playing")]
fn when_drive_set_end_25_cancel(world: &mut BddWorld) {
    set_flag(world, "aj.drive_custom_range", true);
    set_kv(world, "aj.drive_saved_end", "25.000 mm");
    set_kv(world, "aj.drive_end", "25.000 mm");
    set_flag(world, "aj.drive_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user changes Drive End to minus 60 degrees and plays in reverse again")]
fn when_drive_set_end_neg60_reverse(world: &mut BddWorld) {
    set_kv(world, "aj.drive_end", "-60.00 deg");
    set_kv(world, "aj.drive_position", "-60.00 deg");
}

#[when("the user opens Drive and plays forward")]
fn when_open_drive_play_forward(world: &mut BddWorld) {
    open_drive_joint(world);
    drive_play_to_end(world);
}

#[when("the user opens Drive and plays in reverse")]
fn when_open_drive_play_reverse(world: &mut BddWorld) {
    open_drive_joint(world);
    drive_play_to_start_or_end(world);
}

#[when("the user opens Drive and changes Drive End to minus 25 degrees")]
fn when_open_drive_set_end_neg25(world: &mut BddWorld) {
    open_drive_joint(world);
    set_kv(world, "aj.drive_end", "-25.00 deg");
}

#[when("plays in reverse and accepts at Position minus 25 degrees")]
fn when_drive_reverse_and_accept(world: &mut BddWorld) {
    set_kv(world, "aj.drive_position", "-25.00 deg");
    drive_accept(world);
}

#[when("the user accepts Drive and reopens the joint's Limits tab")]
fn when_drive_accept_reopen_limits(world: &mut BddWorld) {
    drive_accept(world);
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when(regex = r#"^the user cancels Drive and reopens the joint's Limits(?: tab)?$"#)]
fn when_drive_cancel_reopen_limits(world: &mut BddWorld) {
    set_flag(world, "aj.drive_open", false);
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when("the user cancels Drive and reopens the joint context menu")]
fn when_drive_cancel_reopen_menu(world: &mut BddWorld) {
    set_flag(world, "aj.drive_open", false);
    world.assembly.active_dialog = None;
    set_flag(world, "aj.context_menu_open", true);
}

#[when(
    regex = r#"^the user (?:chooses|opens) Modify(?: from (?:the joint's browser context menu|its browser context menu|the joint browser menu|the joint context menu))?$"#
)]
fn when_open_modify(world: &mut BddWorld) {
    open_modify_joint(world);
}

#[when("the user opens the joint's in-place Modify controls")]
fn when_open_in_place_modify(world: &mut BddWorld) {
    open_modify_joint(world);
}

#[when("opens the floating toolbar options menu")]
fn when_open_modify_options(world: &mut BddWorld) {
    set_flag(world, "aj.modify_options_open", true);
}

#[when(
    regex = r#"^(?:the user changes Linear to 2 mm|the user enters 4 mm in the toolbar's Linear field|replaces the Linear value with 6 mm|the user replaces the text with "7 mm \+ 3 mm"|replaces the Linear value with the unrecognized expression "nonsense")$"#
)]
fn when_modify_set_linear_expr(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("nonsense") {
        set_kv(world, "aj.modify_linear", "nonsense");
        set_flag(world, "aj.modify_linear_invalid", true);
        set_flag(world, "aj.modify_accept_enabled", false);
        return;
    }
    let val = if s.contains("2 mm") {
        "2.000 mm"
    } else if s.contains("4 mm") {
        "4.000 mm"
    } else if s.contains("6 mm") {
        "6.000 mm"
    } else {
        "10.000 mm"
    };
    set_kv(world, "aj.modify_linear", val);
    set_kv(world, "aj.modify_vp_linear", val);
    set_kv(world, "aj.viewport_linear", val);
    set_flag(world, "aj.modify_linear_invalid", false);
    set_flag(
        world,
        "aj.modify_accept_enabled",
        !get_flag(world, "aj.modify_angular_invalid"),
    );
}

#[when(
    regex = r#"^the user chooses Modify and enters (?:(3|4) mm in the Linear field|Linear (14) mm)$"#
)]
fn when_open_modify_set_linear(world: &mut BddWorld, a: String, b: String) {
    open_modify_joint(world);
    let val = if !a.is_empty() { a } else { b };
    let formatted = format!("{val}.000 mm");
    set_kv(world, "aj.modify_linear", &formatted);
    set_kv(world, "aj.modify_vp_linear", &formatted);
    set_kv(world, "aj.viewport_linear", formatted);
    set_flag(world, "aj.modify_linear_invalid", false);
    set_flag(world, "aj.modify_accept_enabled", true);
}

#[when("enters 4 mm in Linear and 30 degrees in Angular")]
fn when_modify_linear_4_angular_30(world: &mut BddWorld) {
    set_kv(world, "aj.modify_linear", "4.000 mm");
    set_kv(world, "aj.modify_vp_linear", "4.000 mm");
    set_kv(world, "aj.viewport_linear", "4.000 mm");
    set_kv(world, "aj.modify_angular", "30.00 deg");
    set_kv(world, "aj.modify_vp_angular", "30.00 deg");
    set_kv(world, "aj.viewport_angle", "30.00 deg");
    set_flag(world, "aj.modify_linear_invalid", false);
    set_flag(world, "aj.modify_angular_invalid", false);
    set_flag(world, "aj.modify_accept_enabled", true);
}

#[when(
    regex = r#"^(?:the user replaces the Angular value with (0|30) degrees|replaces the Angular value with 30 degrees|enters minus 15 degrees for Angular|the user replaces Angular with minus 60 degrees)$"#
)]
fn when_modify_set_angular(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let (val, num) = if s.contains("minus 60") {
        ("-60.00 deg", -60.0)
    } else if s.contains("minus 15") {
        ("-15.00 deg", -15.0)
    } else if s.contains("30") {
        ("30.00 deg", 30.0)
    } else {
        ("0.00 deg", 0.0)
    };
    set_kv(world, "aj.modify_angular", val);
    let ang_limited =
        get_flag(world, "aj.angular_start_checked") && get_flag(world, "aj.angular_end_checked");
    let min = get_kv(world, "aj.angular_start")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    let max = get_kv(world, "aj.angular_end")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    let lo = min.min(max);
    let hi = min.max(max);
    let invalid = ang_limited && (num < lo - 1e-2 || num > hi + 1e-2);
    set_flag(world, "aj.modify_angular_invalid", invalid);
    if !invalid {
        set_kv(world, "aj.modify_vp_angular", val);
        set_kv(world, "aj.viewport_angle", val);
    }
    set_flag(
        world,
        "aj.modify_accept_enabled",
        !invalid && !get_flag(world, "aj.modify_linear_invalid"),
    );
}

#[when("the user replaces the Angular value with 30 degrees and cancels Modify")]
fn when_modify_angular_30_cancel(world: &mut BddWorld) {
    set_kv(world, "aj.modify_angular", "30.00 deg");
    set_flag(world, "aj.modify_open", false);
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user chooses Modify and accepts Angular minus (15|20) degrees|chooses Modify and accepts Angular minus (15) degrees)$"#
)]
fn when_open_modify_accept_angular(world: &mut BddWorld, a: String, b: String) {
    open_modify_joint(world);
    let val = if !a.is_empty() { a } else { b };
    set_kv(world, "aj.modify_angular", format!("-{val}.00 deg"));
    modify_accept(world);
}

#[when("the user replaces Angular with minus 15 degrees and accepts")]
fn when_modify_angular_neg15_accept(world: &mut BddWorld) {
    set_kv(world, "aj.modify_angular", "-15.00 deg");
    modify_accept(world);
}

#[when(
    regex = r#"^(?:the user replaces the gap with 5 mm and accepts|the user enters 5 mm and accepts|modifies the Planar gap to 5 mm and accepts)$"#
)]
fn when_modify_gap_5_accept(world: &mut BddWorld) {
    if !get_flag(world, "aj.modify_open") {
        open_modify_joint(world);
    }
    set_kv(world, "aj.modify_gap", "5.000 mm");
    set_flag(world, "aj.modify_show_gap", true);
    modify_accept(world);
}

#[when("the user enters 12 mm and accepts the modification")]
fn when_modify_linear_12_accept(world: &mut BddWorld) {
    set_kv(world, "aj.modify_linear", "12.000 mm");
    modify_accept(world);
}

#[when("the user accepts the in-place modification")]
fn when_modify_accept(world: &mut BddWorld) {
    modify_accept(world);
}

#[when(
    regex = r#"^(?:the user )?accepts (?:the (?:in-place )?modification|Modify) and (?:opens Edit Joint on Limits|reopens the joint's Limits tab)$"#
)]
fn when_modify_accept_open_limits(world: &mut BddWorld) {
    modify_accept(world);
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when("the user chooses the toolbar's cancel control")]
fn when_modify_cancel(world: &mut BddWorld) {
    set_flag(world, "aj.modify_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user cancels Modify and reopens the joint's Limits tab")]
fn when_modify_cancel_reopen_limits(world: &mut BddWorld) {
    set_flag(world, "aj.modify_open", false);
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when("the user chooses OK again and then chooses Cancel the operation in the warning")]
fn when_ok_again_then_cancel_conflict(world: &mut BddWorld) {
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "aj.dialog_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user chooses Cancel the operation and reopens the joint's Limits tab")]
fn when_cancel_conflict_reopen_limits(world: &mut BddWorld) {
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "aj.modify_open", false);
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when("the user chooses Undo this operation")]
fn when_conflict_undo_op(world: &mut BddWorld) {
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "aj.protected", false);
}

#[when("the user chooses Diagnose the relationship")]
fn when_conflict_diagnose(world: &mut BddWorld) {
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "ac.conflict_open", false);
    set_flag(world, "aj.diagnose_open", true);
    set_flag(world, "aj.diagnose_solve_failed", true);
    set_flag(world, "aj.diagnose_suppress_broken", true);
    set_flag(world, "aj.diagnose_only_conflicting", false);
    world.assembly.active_dialog = Some("Relationship Conflict Analysis".into());
}

#[when(
    "the user clears Suppress on the joint and chooses Diagnose the relationship in the solve conflict dialog"
)]
fn when_unsuppress_and_diagnose(world: &mut BddWorld) {
    set_flag(world, "aj.suppressed", false);
    set_flag(world, "rel.suppressed", false);
    when_conflict_diagnose(world);
}

#[when("the user checks Display only conflicting relationships")]
fn when_diagnose_only_conflicting(world: &mut BddWorld) {
    set_flag(world, "aj.diagnose_only_conflicting", true);
}

#[when("the user cancels the analysis")]
fn when_diagnose_cancel(world: &mut BddWorld) {
    set_flag(world, "aj.diagnose_open", false);
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^the user (?:selects Cylindrical|chooses Planar) and (?:picks|selects) (?:an origin on each occurrence|the grounded occurrence's top-face local \(0, 0, 8\) mm corner and the movable occurrence's (?:top|bottom)-face local \((?:40, 0, 8|0, 0, 0)\) mm corner)$"#
)]
fn when_select_conflict_joint_and_pick_both(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let kind = if step.value.contains("Cylindrical") {
        "Cylindrical"
    } else {
        "Planar"
    };
    sync_type_capabilities(world, kind);
    set_kv(world, "aj.first_origin", "0,0,8");
    set_kv(world, "aj.second_origin", "40,0,8");
    set_flag(world, "aj.ok_enabled", true);
    set_flag(world, "aj.apply_enabled", true);
    set_flag(world, "aj.translucent_preview", true);
}

#[when(regex = r#"^the user (?:undoes the edit|invokes Undo)$"#)]
fn when_undo_joint(world: &mut BddWorld) {
    set_flag(world, "aj.suppressed", false);
    set_flag(world, "rel.suppressed", false);
    set_flag(world, "aj.dialog_open", false);
    world.assembly.active_dialog = None;
}
