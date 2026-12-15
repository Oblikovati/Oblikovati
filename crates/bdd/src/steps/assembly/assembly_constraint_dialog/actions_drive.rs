// SPDX-License-Identifier: GPL-2.0-only
//! Drive, Modify, Recover, browser context-menu ops, and setup builders for `assembly-constraint-dialog`.

use super::{
    actions::{
        accept_dialog, open_edit_last, open_place_on, pick_reference, select_solution, set_name,
        set_value_text,
    },
    state::{
        clear_highlights, drive_end_text, drive_position, drive_start_text, format_with_unit,
        last_rel_kind, parse_number, rel_flag, rel_kv, rel_offset, set_counter, set_rel_flag,
        set_rel_kv,
    },
    wire_ops::solve_and_refresh_wire,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};

pub(super) fn create_origin_constraint(
    world: &mut BddWorld,
    type_index: u8,
    solution: u8,
    plane: &str,
    value_text: &str,
) {
    open_place_on(world, "Assembly", type_index, solution);
    pick_reference(world, plane, "plane", true, 0.0);
    pick_reference(world, &format!("Occ:{plane}"), "plane", true, 0.0);
    if !value_text.is_empty() {
        set_value_text(world, value_text);
    }
    accept_dialog(world);
}

pub(super) fn create_face_angle(
    world: &mut BddWorld,
    solution: u8,
    angle_deg: &str,
    third_edge: Option<&str>,
    custom_name: Option<&str>,
) {
    open_place_on(world, "Assembly", 1, solution);
    pick_reference(world, "Face:1", "planar", true, 0.0);
    pick_reference(world, "Face:2", "planar", true, 0.0);
    if let Some(edge) = third_edge {
        pick_reference(world, edge, "edge", false, 0.0);
    }
    set_value_text(world, angle_deg);
    if let Some(name) = custom_name {
        set_name(world, name);
    }
    accept_dialog(world);
}

pub(super) fn seed_inconsistent_transitional(world: &mut BddWorld) {
    open_place_on(world, "Transitional", 0, 0);
    pick_reference(world, "Curved:1", "curved", false, 0.0);
    pick_reference(world, "Curved:2", "curved", false, 0.0);
    accept_dialog(world);
    set_rel_flag(world, "Transitional", "inconsistent", true);
    set_rel_flag(world, "Transitional", "suppressed", false);
}

pub(super) fn set_suppressed_for(world: &mut BddWorld, kind: &str, suppressed: bool) {
    if !suppressed && rel_flag(world, kind, "inconsistent") && rel_flag(world, kind, "suppressed") {
        set_flag(world, "acd.conflict.open", true);
        set_kv(world, "acd.conflict.kind", "unsuppress");
        return;
    }
    set_rel_flag(world, kind, "suppressed", suppressed);
    solve_and_refresh_wire(world);
}

pub(super) fn toggle_suppress_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Flush").to_owned();
    let cur = rel_flag(world, &kind, "suppressed");
    set_suppressed_for(world, &kind, !cur);
}

pub(super) fn set_suppressed_last(world: &mut BddWorld, suppressed: bool) {
    let kind = last_rel_kind(world).unwrap_or("Flush").to_owned();
    set_suppressed_for(world, &kind, suppressed);
}

pub(super) fn toggle_lock_rotation_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Insert").to_owned();
    let cur = rel_flag(world, &kind, "lock_rotation");
    set_rel_flag(world, &kind, "lock_rotation", !cur);
}

pub(super) fn toggle_visibility_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Insert").to_owned();
    let cur = rel_flag(world, &kind, "visible");
    set_rel_flag(world, &kind, "visible", !cur);
    set_flag(world, "acd.glyphs.visible", !cur);
}

pub(super) fn repeat_constraint_last(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 0);
}

pub(super) fn other_half_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Insert").to_owned();
    set_kv(world, "acd.browser.selected_rel", kind);
    set_flag(world, "acd.browser.expanded_occs", true);
}

// --- Drive ---

fn drive_unit_for(kind: &str) -> &'static str {
    if kind == "Angle" { "deg" } else { "mm" }
}

fn update_drive_ok(world: &mut BddWorld) {
    let kind = get_kv(world, "acd.drive.kind")
        .unwrap_or("Flush")
        .to_owned();
    let pos = drive_position(world);
    let has_limits = rel_flag(world, &kind, "has_limits");
    let use_resting = rel_flag(world, &kind, "use_resting");
    let min_v = rel_kv(world, &kind, "min_text").and_then(parse_number);
    let max_v = rel_kv(world, &kind, "max_text").and_then(parse_number);
    let out_of_range = has_limits
        && use_resting
        && (min_v.is_some_and(|mn| pos < mn) || max_v.is_some_and(|mx| pos > mx));
    set_flag(world, "acd.drive.ok_enabled", !out_of_range);
}

pub(super) fn open_drive_for(world: &mut BddWorld, kind: &str) {
    let unit = drive_unit_for(kind);
    let current = rel_offset(world, kind);
    let prior_start = get_kv(world, &format!("acd.drive.prior_start.{kind}"))
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let prior_end = get_kv(world, &format!("acd.drive.prior_end.{kind}"))
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let start_text = prior_start.unwrap_or_else(|| format_with_unit(current, unit));
    let start_num = parse_number(&start_text).unwrap_or(current);
    let end_text = prior_end.unwrap_or_else(|| format_with_unit(start_num + 10.0, unit));
    set_flag(world, "acd.drive.open", true);
    set_kv(world, "acd.drive.kind", kind);
    set_kv(world, "acd.drive.position", current.to_string());
    set_kv(world, "acd.drive.pre_offset", current.to_string());
    set_kv(world, "acd.drive.start", start_text);
    set_kv(world, "acd.drive.end", end_text);
    set_kv(world, "acd.drive.pause_delay", "0.000 s");
    set_flag(world, "acd.drive.minimize", true);
    set_flag(world, "acd.drive.expanded", false);
    set_kv(world, "acd.drive.warning", "");
    set_flag(world, "acd.preview.has_transform", true);
    world.assembly.active_dialog = Some("Drive".into());
    update_drive_ok(world);
}

pub(super) fn open_drive_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Flush").to_owned();
    open_drive_for(world, &kind);
}

pub(super) fn drive_set_expanded(world: &mut BddWorld, expanded: bool) {
    set_flag(world, "acd.drive.expanded", expanded);
}

pub(super) fn drive_set_start(world: &mut BddWorld, text: &str) {
    set_kv(world, "acd.drive.start", text);
    let kind = get_kv(world, "acd.drive.kind")
        .unwrap_or("Flush")
        .to_owned();
    set_kv(world, &format!("acd.drive.prior_start.{kind}"), text);
}

pub(super) fn drive_set_end(world: &mut BddWorld, text: &str) {
    set_kv(world, "acd.drive.end", text);
    let kind = get_kv(world, "acd.drive.kind")
        .unwrap_or("Flush")
        .to_owned();
    set_kv(world, &format!("acd.drive.prior_end.{kind}"), text);
}

pub(super) fn drive_play_forward(world: &mut BddWorld) {
    let kind = get_kv(world, "acd.drive.kind")
        .unwrap_or("Flush")
        .to_owned();
    if kind == "Tangent" && get_flag(world, "acd.tangent_drive_unsolved") {
        set_kv(
            world,
            "acd.drive.warning",
            "The assembly cannot solve at or near this point",
        );
        return;
    }
    let end_v = parse_number(drive_end_text(world)).unwrap_or(15.0);
    set_kv(world, "acd.drive.position", end_v.to_string());
    set_flag(world, "acd.preview.has_transform", true);
    update_drive_ok(world);
}

pub(super) fn drive_play_backward(world: &mut BddWorld) {
    let start_v = parse_number(drive_start_text(world)).unwrap_or(0.0);
    let end_v = parse_number(drive_end_text(world)).unwrap_or(start_v);
    let target = if end_v < start_v { end_v } else { start_v };
    set_kv(world, "acd.drive.position", target.to_string());
    set_flag(world, "acd.preview.has_transform", true);
    update_drive_ok(world);
}

pub(super) fn drive_go_end(world: &mut BddWorld) {
    drive_play_forward(world);
}

pub(super) fn drive_accept(world: &mut BddWorld) {
    let kind = get_kv(world, "acd.drive.kind")
        .unwrap_or("Flush")
        .to_owned();
    let prev = rel_offset(world, &kind);
    let pos = drive_position(world);
    set_kv(world, "acd.drive.undo_prev", prev.to_string());
    set_kv(world, "acd.drive.undo_kind", kind.clone());
    set_rel_kv(world, &kind, "offset", pos.to_string());
    set_flag(world, "acd.drive.open", false);
    world.assembly.active_dialog = None;
    clear_highlights(world);
    solve_and_refresh_wire(world);
}

pub(super) fn drive_cancel(world: &mut BddWorld) {
    let kind = get_kv(world, "acd.drive.kind")
        .unwrap_or("Flush")
        .to_owned();
    let start = drive_start_text(world).to_owned();
    let end = drive_end_text(world).to_owned();
    set_kv(world, &format!("acd.drive.prior_start.{kind}"), start);
    set_kv(world, &format!("acd.drive.prior_end.{kind}"), end);
    set_flag(world, "acd.drive.open", false);
    world.assembly.active_dialog = None;
    clear_highlights(world);
}

pub(super) fn drive_undo(world: &mut BddWorld) {
    let kind = get_kv(world, "acd.drive.undo_kind")
        .unwrap_or("Angle")
        .to_owned();
    let cur = rel_offset(world, &kind);
    let prev = get_kv(world, "acd.drive.undo_prev")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(40.0);
    set_kv(world, "acd.drive.redo_val", cur.to_string());
    set_rel_kv(world, &kind, "offset", prev.to_string());
    solve_and_refresh_wire(world);
}

pub(super) fn drive_redo(world: &mut BddWorld) {
    let kind = get_kv(world, "acd.drive.undo_kind")
        .unwrap_or("Angle")
        .to_owned();
    let redo = get_kv(world, "acd.drive.redo_val")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(50.0);
    set_rel_kv(world, &kind, "offset", redo.to_string());
    solve_and_refresh_wire(world);
}

// --- Modify ---

pub(super) fn open_modify_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Angle").to_owned();
    let unit = drive_unit_for(&kind);
    let cur = rel_offset(world, &kind);
    set_flag(world, "acd.modify.open", true);
    set_kv(world, "acd.modify.kind", kind);
    set_kv(world, "acd.modify.text", format_with_unit(cur, unit));
    set_flag(world, "acd.modify.invalid", false);
    set_kv(world, "acd.modify.warning", "");
}

pub(super) fn modify_set_text(world: &mut BddWorld, text: &str) {
    set_kv(world, "acd.modify.text", text);
    let invalid = parse_number(text).is_none();
    set_flag(world, "acd.modify.invalid", invalid);
}

pub(super) fn modify_accept(world: &mut BddWorld) {
    let text = get_kv(world, "acd.modify.text").unwrap_or("").to_owned();
    if let Some(v) = parse_number(&text) {
        let kind = get_kv(world, "acd.modify.kind")
            .unwrap_or("Angle")
            .to_owned();
        set_rel_kv(world, &kind, "offset", v.to_string());
        set_flag(world, "acd.modify.open", false);
        set_flag(world, "acd.modify.invalid", false);
        set_kv(world, "acd.modify.warning", "");
        solve_and_refresh_wire(world);
    } else {
        set_flag(world, "acd.modify.invalid", true);
        set_kv(
            world,
            "acd.modify.warning",
            "The expression cannot be evaluated",
        );
    }
}

pub(super) fn modify_cancel(world: &mut BddWorld) {
    set_flag(world, "acd.modify.open", false);
    set_flag(world, "acd.modify.invalid", false);
    set_kv(world, "acd.modify.warning", "");
}

// --- Recover ---

pub(super) fn open_recover_last(world: &mut BddWorld) {
    set_flag(world, "acd.recover.open", true);
    set_kv(world, "acd.recover.stage", "identify");
    set_flag(world, "acd.recover.highlighted", true);
    set_kv(world, "acd.recover.treatment", "edit");
}

pub(super) fn recover_next(world: &mut BddWorld) {
    let next = match get_kv(world, "acd.recover.stage").unwrap_or("identify") {
        "identify" => "examine",
        _ => "treat",
    };
    set_kv(world, "acd.recover.stage", next);
}

pub(super) fn recover_toggle_highlight(world: &mut BddWorld) {
    let cur = get_flag(world, "acd.recover.highlighted");
    set_flag(world, "acd.recover.highlighted", !cur);
}

pub(super) fn recover_finish_edit(world: &mut BddWorld) {
    set_flag(world, "acd.recover.open", false);
    open_edit_last(world);
    select_solution(world, 0);
    set_counter(world, "acd.dialog.second_count", 1);
}
