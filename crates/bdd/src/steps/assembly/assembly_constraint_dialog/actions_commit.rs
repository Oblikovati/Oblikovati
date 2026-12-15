// SPDX-License-Identifier: GPL-2.0-only
//! Commit, Apply/Accept/Close, Conflict, and Edit reopening actions for `assembly-constraint-dialog`.

use super::{
    actions::{open_place_on, recompute_dialog_readiness, validate_dialog_limits},
    state::{
        clear_highlights, default_name_for, dialog_first_ref, dialog_max_enabled, dialog_max_text,
        dialog_min_enabled, dialog_min_text, dialog_mode, dialog_multiselect, dialog_name_text,
        dialog_second_count, dialog_second_kind, dialog_solution, dialog_suppress, dialog_tab,
        dialog_third_offset, dialog_third_ref, dialog_type, dialog_use_resting, dialog_value_text,
        format_with_unit, kind_for, last_rel_kind, parse_number, rel_flag, rel_kv, rel_name,
        rel_offset, rel_solution, rel_wire_id, set_counter, set_rel_flag, set_rel_kv, unit_for,
    },
    wire_ops::{commit_constraint_wire, set_limits_wire, solve_and_refresh_wire},
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};

fn commit_current_dialog(world: &mut BddWorld) {
    let tab = dialog_tab(world).to_owned();
    let ty = dialog_type(world);
    let sol = dialog_solution(world);
    let kind = kind_for(&tab, ty, sol);
    let val = parse_number(dialog_value_text(world)).unwrap_or(0.0);
    let custom_name = dialog_name_text(world).to_owned();
    let name = if custom_name.is_empty() {
        let existing = rel_name(world, kind);
        if existing.is_empty() {
            default_name_for(kind)
        } else {
            existing.to_owned()
        }
    } else {
        custom_name
    };
    let first_e = dialog_first_ref(world).unwrap_or("Face:1").to_owned();
    let second_e = get_kv(world, "acd.dialog.second_ref")
        .unwrap_or("Face:2")
        .to_owned();
    let second_kind = dialog_second_kind(world).to_owned();
    let third_e = dialog_third_ref(world).unwrap_or("EdgeX").to_owned();
    let third_off = dialog_third_offset(world);
    let wire_id = commit_constraint_wire(world, kind, sol, val, &first_e, &second_e, &third_e);
    if let Some(id) = wire_id {
        set_rel_kv(world, kind, "wire_id", id.to_string());
        if dialog_max_enabled(world) || dialog_min_enabled(world) {
            set_limits_wire(
                world,
                id,
                dialog_min_enabled(world),
                parse_number(dialog_min_text(world)).unwrap_or(0.0),
                dialog_max_enabled(world),
                parse_number(dialog_max_text(world)).unwrap_or(0.0),
                dialog_use_resting(world),
                val,
            );
        }
    }
    set_rel_flag(world, kind, "exists", true);
    set_rel_kv(world, kind, "name", name.clone());
    set_rel_kv(world, kind, "offset", val.to_string());
    set_rel_kv(world, kind, "tab", tab);
    set_counter(world, &format!("acd.rel.{kind}.type"), usize::from(ty));
    set_counter(world, &format!("acd.rel.{kind}.solution"), usize::from(sol));
    set_rel_flag(world, kind, "suppressed", dialog_suppress(world));
    set_rel_flag(
        world,
        kind,
        "has_limits",
        dialog_max_enabled(world) || dialog_min_enabled(world),
    );
    set_rel_flag(world, kind, "max_enabled", dialog_max_enabled(world));
    set_rel_flag(world, kind, "min_enabled", dialog_min_enabled(world));
    set_rel_kv(world, kind, "max_text", dialog_max_text(world).to_owned());
    set_rel_kv(world, kind, "min_text", dialog_min_text(world).to_owned());
    set_rel_flag(world, kind, "use_resting", dialog_use_resting(world));
    set_rel_kv(world, kind, "first_ref", first_e);
    set_rel_kv(
        world,
        kind,
        "first_kind",
        get_kv(world, "acd.dialog.first_kind")
            .unwrap_or("planar")
            .to_owned(),
    );
    set_rel_kv(world, kind, "second_ref", second_e);
    set_rel_kv(world, kind, "second_kind", second_kind);
    set_rel_kv(world, kind, "third_ref", third_e);
    set_rel_kv(world, kind, "third_offset", third_off.to_string());
    set_kv(world, "acd.rel.last_kind", kind);
    if !world.assembly.relationship_names.iter().any(|n| n == &name) {
        world.assembly.relationship_names.push(name);
    }
}

pub(super) fn apply_dialog(world: &mut BddWorld) {
    if !validate_dialog_limits(world, "value") {
        return;
    }
    if get_flag(world, "acd.seed_conflict")
        || (dialog_multiselect(world) && dialog_second_count(world) >= 2)
    {
        let ckind = if dialog_multiselect(world) && dialog_second_count(world) >= 2 {
            "multi"
        } else {
            "single"
        };
        set_flag(world, "acd.conflict.open", true);
        set_kv(world, "acd.conflict.kind", ckind);
        return;
    }
    commit_current_dialog(world);
    let tab = dialog_tab(world).to_owned();
    let ty = dialog_type(world);
    let sol = dialog_solution(world);
    open_place_on(world, &tab, ty, sol);
}

pub(super) fn accept_dialog(world: &mut BddWorld) {
    if !validate_dialog_limits(world, "value") {
        return;
    }
    let is_edit = dialog_mode(world) == "edit";
    let tab = dialog_tab(world).to_owned();
    let ty = dialog_type(world);
    let sol = dialog_solution(world);
    let kind = kind_for(&tab, ty, sol);
    if is_edit
        && rel_flag(world, kind, "inconsistent")
        && rel_flag(world, kind, "suppressed")
        && !dialog_suppress(world)
    {
        set_flag(world, "acd.conflict.open", true);
        set_kv(world, "acd.conflict.kind", "unsuppress");
        set_flag(world, "acd.dialog.open", false);
        clear_highlights(world);
        return;
    }
    if !is_edit
        && (get_flag(world, "acd.seed_conflict")
            || (dialog_multiselect(world) && dialog_second_count(world) >= 2))
    {
        let ckind = if dialog_multiselect(world) && dialog_second_count(world) >= 2 {
            "multi"
        } else {
            "single"
        };
        set_flag(world, "acd.conflict.open", true);
        set_kv(world, "acd.conflict.kind", ckind);
        return;
    }
    commit_current_dialog(world);
    set_flag(world, "acd.dialog.open", false);
    world.assembly.active_dialog = None;
    clear_highlights(world);
}

pub(super) fn close_dialog(world: &mut BddWorld) {
    set_flag(world, "acd.dialog.open", false);
    world.assembly.active_dialog = None;
    clear_highlights(world);
}

pub(super) fn conflict_choice(world: &mut BddWorld, choice: &str) {
    set_flag(world, "acd.conflict.open", false);
    match choice {
        "edit" => {
            set_flag(world, "acd.dialog.open", true);
            world.assembly.active_dialog = Some("Place Constraint".into());
        }
        "cancel" => {
            set_flag(world, "acd.dialog.open", false);
            world.assembly.active_dialog = None;
            clear_highlights(world);
        }
        "accept" => {
            set_flag(world, "acd.seed_conflict", false);
            commit_current_dialog(world);
            set_flag(world, "acd.dialog.open", false);
            world.assembly.active_dialog = None;
            clear_highlights(world);
        }
        "undo_suppression" => {
            if let Some(k) = last_rel_kind(world).map(ToOwned::to_owned) {
                set_rel_flag(world, &k, "suppressed", true);
            }
            set_flag(world, "acd.dialog.open", false);
            world.assembly.active_dialog = None;
            clear_highlights(world);
        }
        _ => {}
    }
}

pub(super) fn open_edit_last(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Flush").to_owned();
    let tab = rel_kv(world, &kind, "tab").unwrap_or("Assembly").to_owned();
    let ty = world
        .assembly
        .counters
        .get(&format!("acd.rel.{kind}.type"))
        .copied()
        .unwrap_or(0) as u8;
    let sol = rel_solution(world, &kind);
    let offset = rel_offset(world, &kind);
    let unit = unit_for(&tab, ty);
    let val_text = format_with_unit(offset, unit);
    set_flag(world, "acd.dialog.open", true);
    set_kv(world, "acd.dialog.mode", "edit");
    set_kv(world, "acd.dialog.tab", tab);
    set_counter(world, "acd.dialog.type", usize::from(ty));
    set_counter(world, "acd.dialog.solution", usize::from(sol));
    set_kv(world, "acd.dialog.unit", unit);
    set_kv(world, "acd.dialog.value_text", val_text);
    set_kv(
        world,
        "acd.dialog.name_text",
        rel_name(world, &kind).to_owned(),
    );
    set_flag(
        world,
        "acd.dialog.suppress",
        rel_flag(world, &kind, "suppressed"),
    );
    set_flag(
        world,
        "acd.dialog.use_resting",
        rel_flag(world, &kind, "use_resting"),
    );
    set_flag(
        world,
        "acd.dialog.max_enabled",
        rel_flag(world, &kind, "max_enabled"),
    );
    set_flag(
        world,
        "acd.dialog.min_enabled",
        rel_flag(world, &kind, "min_enabled"),
    );
    set_kv(
        world,
        "acd.dialog.max_text",
        rel_kv(world, &kind, "max_text").unwrap_or("").to_owned(),
    );
    set_kv(
        world,
        "acd.dialog.min_text",
        rel_kv(world, &kind, "min_text").unwrap_or("").to_owned(),
    );
    set_kv(
        world,
        "acd.dialog.first_ref",
        rel_kv(world, &kind, "first_ref")
            .unwrap_or("Face:1")
            .to_owned(),
    );
    set_kv(
        world,
        "acd.dialog.first_kind",
        rel_kv(world, &kind, "first_kind")
            .unwrap_or("planar")
            .to_owned(),
    );
    set_counter(world, "acd.dialog.second_count", 1);
    set_kv(
        world,
        "acd.dialog.second_ref",
        rel_kv(world, &kind, "second_ref")
            .unwrap_or("Face:2")
            .to_owned(),
    );
    set_kv(
        world,
        "acd.dialog.second_kind",
        rel_kv(world, &kind, "second_kind")
            .unwrap_or("planar")
            .to_owned(),
    );
    let third = rel_kv(world, &kind, "third_ref").unwrap_or("").to_owned();
    set_kv(world, "acd.dialog.third_ref", third.clone());
    set_kv(
        world,
        "acd.dialog.third_offset",
        rel_kv(world, &kind, "third_offset")
            .unwrap_or("0")
            .to_owned(),
    );
    set_counter(world, "acd.dialog.active_selector", 0);
    set_kv(world, "acd.dialog.warning", "");
    set_flag(world, "acd.dialog.min_invalid", false);
    set_flag(world, "acd.dialog.max_invalid", false);
    set_flag(world, "acd.dialog.value_invalid", false);
    let h_count = if third.is_empty() { 2 } else { 3 };
    set_counter(world, "acd.highlights.count", h_count);
    set_counter(world, "acd.highlights.planes", h_count);
    world.assembly.active_dialog = Some("Edit Constraint".into());
    recompute_dialog_readiness(world);
    let _ = rel_wire_id(world, &kind);
    solve_and_refresh_wire(world);
}
