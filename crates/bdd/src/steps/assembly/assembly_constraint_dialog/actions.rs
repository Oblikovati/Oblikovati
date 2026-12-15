// SPDX-License-Identifier: GPL-2.0-only
//! Dialog, selection, and limit state transitions for `assembly-constraint-dialog`.

use super::state::{
    clear_highlights, default_value_for, dialog_active_selector, dialog_first_ref,
    dialog_max_enabled, dialog_max_text, dialog_min_enabled, dialog_min_text, dialog_mode,
    dialog_multiselect, dialog_second_count, dialog_solution, dialog_suppress, dialog_tab,
    dialog_third_ref, dialog_type, dialog_use_resting, dialog_value_text, parse_number,
    set_counter, unit_for,
};
use crate::{
    steps::assembly::helpers::{ensure_assembly_document, get_kv, set_flag, set_kv},
    world::BddWorld,
};

pub(super) use super::actions_commit::{
    accept_dialog, apply_dialog, close_dialog, conflict_choice, open_edit_last,
};

pub(super) fn recompute_dialog_readiness(world: &mut BddWorld) {
    let tab = dialog_tab(world).to_owned();
    let ty = dialog_type(world);
    let sol = dialog_solution(world);
    let has_first = dialog_first_ref(world).is_some();
    let sec_count = dialog_second_count(world);
    let has_third = dialog_third_ref(world).is_some();
    let needs_third = (tab == "Assembly" && ty == 4) || (tab == "Assembly" && ty == 1 && sol == 2);
    let ready = has_first && sec_count >= 1 && (!needs_third || has_third);
    let is_edit = dialog_mode(world) == "edit";
    set_flag(world, "acd.dialog.ok_enabled", ready);
    set_flag(world, "acd.dialog.apply_enabled", ready && !is_edit);
    let preview = ready && !dialog_suppress(world);
    set_flag(world, "acd.dialog.preview_active", preview);
    set_flag(world, "acd.preview.has_transform", preview);
    if dialog_multiselect(world) && sec_count >= 2 {
        set_flag(world, "acd.dialog.translucent_preview", true);
    }
    let prompt = if !has_first {
        "Select first geometry to constrain"
    } else if sec_count == 0 {
        "Select second geometry to constrain"
    } else if dialog_multiselect(world) && dialog_active_selector(world) == 1 {
        "Select more geometry or Shift-click to deselect"
    } else if needs_third && !has_third {
        if ty == 4 {
            "Select symmetry plane"
        } else {
            "Select reference vector"
        }
    } else if dialog_active_selector(world) == 1 {
        "Select second geometry to constrain"
    } else if dialog_active_selector(world) == 2 {
        if ty == 4 {
            "Select symmetry plane"
        } else {
            "Select reference vector"
        }
    } else {
        "Ready"
    };
    set_kv(world, "acd.dialog.status_prompt", prompt);
}

pub(super) fn open_place_on(world: &mut BddWorld, tab: &str, type_index: u8, solution: u8) {
    ensure_assembly_document(world);
    set_flag(world, "acd.dialog.open", true);
    set_kv(world, "acd.dialog.mode", "place");
    set_kv(world, "acd.dialog.tab", tab);
    set_counter(world, "acd.dialog.type", usize::from(type_index));
    set_counter(world, "acd.dialog.solution", usize::from(solution));
    set_kv(world, "acd.dialog.unit", unit_for(tab, type_index));
    set_kv(
        world,
        "acd.dialog.value_text",
        default_value_for(tab, type_index),
    );
    set_counter(world, "acd.dialog.active_selector", 0);
    set_flag(world, "acd.dialog.multiselect", false);
    set_flag(world, "acd.dialog.suppress", false);
    set_flag(world, "acd.dialog.use_resting", false);
    set_flag(world, "acd.dialog.max_enabled", false);
    set_flag(world, "acd.dialog.min_enabled", false);
    set_kv(world, "acd.dialog.max_text", "");
    set_kv(world, "acd.dialog.min_text", "");
    set_kv(world, "acd.dialog.name_text", "");
    set_kv(world, "acd.dialog.first_ref", "");
    set_counter(world, "acd.dialog.second_count", 0);
    set_kv(world, "acd.dialog.second_kind", "");
    set_kv(world, "acd.dialog.third_ref", "");
    set_kv(world, "acd.dialog.third_offset", "0");
    set_kv(world, "acd.dialog.warning", "");
    set_flag(world, "acd.dialog.min_invalid", false);
    set_flag(world, "acd.dialog.max_invalid", false);
    set_flag(world, "acd.dialog.value_invalid", false);
    set_flag(world, "acd.dialog.translucent_preview", false);
    clear_highlights(world);
    world.assembly.active_dialog = Some("Place Constraint".into());
    recompute_dialog_readiness(world);
}

pub(super) fn select_tab(world: &mut BddWorld, tab: &str) {
    set_kv(world, "acd.dialog.tab", tab);
    set_counter(world, "acd.dialog.type", 0);
    set_counter(world, "acd.dialog.solution", 0);
    set_kv(world, "acd.dialog.unit", unit_for(tab, 0));
    set_kv(world, "acd.dialog.value_text", default_value_for(tab, 0));
    set_counter(world, "acd.dialog.active_selector", 0);
    recompute_dialog_readiness(world);
}

pub(super) fn select_type(world: &mut BddWorld, type_index: u8) {
    let tab = dialog_tab(world).to_owned();
    set_counter(world, "acd.dialog.type", usize::from(type_index));
    set_counter(world, "acd.dialog.solution", 0);
    set_kv(world, "acd.dialog.unit", unit_for(&tab, type_index));
    set_kv(
        world,
        "acd.dialog.value_text",
        default_value_for(&tab, type_index),
    );
    recompute_dialog_readiness(world);
}

pub(super) fn select_solution(world: &mut BddWorld, solution: u8) {
    let tab = dialog_tab(world).to_owned();
    let ty = dialog_type(world);
    set_counter(world, "acd.dialog.solution", usize::from(solution));
    if tab == "Assembly" && ty == 1 && solution == 2 && dialog_third_ref(world).is_none() {
        set_counter(world, "acd.dialog.active_selector", 2);
    }
    if tab == "Assembly" && ty == 1 && solution == 0 {
        set_flag(world, "acd.dialog.max_enabled", false);
        set_flag(world, "acd.dialog.min_enabled", false);
    }
    recompute_dialog_readiness(world);
}

pub(super) fn set_expanded(world: &mut BddWorld, expanded: bool) {
    set_flag(world, "acd.dialog.expanded", expanded);
}

pub(super) fn set_multiselect(world: &mut BddWorld, multi: bool) {
    set_flag(world, "acd.dialog.multiselect", multi);
    if multi {
        set_counter(world, "acd.dialog.active_selector", 1);
    }
    recompute_dialog_readiness(world);
}

pub(super) fn set_active_selector(world: &mut BddWorld, sel: usize) {
    set_counter(world, "acd.dialog.active_selector", sel);
    if sel == 1 {
        set_counter(world, "acd.dialog.second_count", 0);
        set_kv(world, "acd.dialog.second_kind", "");
    } else if sel == 2 {
        set_kv(world, "acd.dialog.third_ref", "");
    }
    recompute_dialog_readiness(world);
}

pub(super) fn pick_reference(
    world: &mut BddWorld,
    ref_label: &str,
    ref_kind: &str,
    is_plane: bool,
    offset_mm: f64,
) {
    let sel = dialog_active_selector(world);
    let tab = dialog_tab(world).to_owned();
    let ty = dialog_type(world);
    let sol = dialog_solution(world);
    if sel == 0 {
        set_kv(world, "acd.dialog.first_ref", ref_label);
        set_kv(world, "acd.dialog.first_kind", ref_kind);
        set_counter(world, "acd.dialog.active_selector", 1);
    } else if sel == 1 {
        let next_count = if dialog_multiselect(world) {
            dialog_second_count(world) + 1
        } else {
            1
        };
        set_counter(world, "acd.dialog.second_count", next_count);
        set_kv(world, "acd.dialog.second_ref", ref_label);
        set_kv(world, "acd.dialog.second_kind", ref_kind);
        if !dialog_multiselect(world) {
            let needs_third =
                (tab == "Assembly" && ty == 4) || (tab == "Assembly" && ty == 1 && sol == 2);
            if needs_third {
                set_counter(world, "acd.dialog.active_selector", 2);
            }
        }
    } else {
        set_kv(world, "acd.dialog.third_ref", ref_label);
        set_kv(world, "acd.dialog.third_offset", offset_mm.to_string());
    }
    let h_count = world
        .assembly
        .counters
        .get("acd.highlights.count")
        .copied()
        .unwrap_or(0)
        + 1;
    set_counter(world, "acd.highlights.count", h_count);
    if is_plane {
        let p_count = world
            .assembly
            .counters
            .get("acd.highlights.planes")
            .copied()
            .unwrap_or(0)
            + 1;
        set_counter(world, "acd.highlights.planes", p_count);
    }
    recompute_dialog_readiness(world);
}

pub(super) fn validate_dialog_limits(world: &mut BddWorld, edited_field: &str) -> bool {
    set_flag(world, "acd.dialog.min_invalid", false);
    set_flag(world, "acd.dialog.max_invalid", false);
    set_flag(world, "acd.dialog.value_invalid", false);
    let min_on = dialog_min_enabled(world);
    let max_on = dialog_max_enabled(world);
    let min_v = parse_number(dialog_min_text(world));
    let max_v = parse_number(dialog_max_text(world));
    let val_v = parse_number(dialog_value_text(world));
    if min_on
        && max_on
        && let (Some(mn), Some(mx)) = (min_v, max_v)
        && mn > mx
    {
        if edited_field == "max" {
            set_flag(world, "acd.dialog.max_invalid", true);
        } else {
            set_flag(world, "acd.dialog.min_invalid", true);
        }
        set_kv(
            world,
            "acd.dialog.warning",
            "The expression evaluates out of the expected range",
        );
        return false;
    }
    if dialog_use_resting(world)
        && let Some(v) = val_v
    {
        let below = min_on && min_v.is_some_and(|mn| v < mn);
        let above = max_on && max_v.is_some_and(|mx| v > mx);
        if below || above {
            set_flag(world, "acd.dialog.value_invalid", true);
            set_kv(
                world,
                "acd.dialog.warning",
                "The expression evaluates out of the expected range",
            );
            return false;
        }
    }
    set_kv(world, "acd.dialog.warning", "");
    true
}

pub(super) fn set_value_text(world: &mut BddWorld, text: &str) {
    set_kv(world, "acd.dialog.value_text", text);
    validate_dialog_limits(world, "value");
}

pub(super) fn set_max_enabled(world: &mut BddWorld, enabled: bool) {
    set_flag(world, "acd.dialog.max_enabled", enabled);
    if enabled
        && get_kv(world, "acd.dialog.max_text")
            .unwrap_or("")
            .is_empty()
    {
        let cur = dialog_value_text(world).to_owned();
        set_kv(world, "acd.dialog.max_text", cur);
    }
    if !enabled && dialog_type(world) == 1 {
        set_flag(world, "acd.dialog.min_enabled", false);
    }
}

pub(super) fn set_min_enabled(world: &mut BddWorld, enabled: bool) {
    set_flag(world, "acd.dialog.min_enabled", enabled);
    if enabled
        && get_kv(world, "acd.dialog.min_text")
            .unwrap_or("")
            .is_empty()
    {
        let cur = dialog_value_text(world).to_owned();
        set_kv(world, "acd.dialog.min_text", cur);
    }
    if !enabled && dialog_type(world) == 1 {
        set_flag(world, "acd.dialog.max_enabled", false);
    }
}

pub(super) fn set_max_text(world: &mut BddWorld, text: &str) {
    set_kv(world, "acd.dialog.max_text", text);
    validate_dialog_limits(world, "max");
}

pub(super) fn set_min_text(world: &mut BddWorld, text: &str) {
    set_kv(world, "acd.dialog.min_text", text);
    validate_dialog_limits(world, "min");
}

pub(super) fn set_use_resting(world: &mut BddWorld, enabled: bool) {
    set_flag(world, "acd.dialog.use_resting", enabled);
    if enabled
        && dialog_type(world) == 1
        && !dialog_max_enabled(world)
        && !dialog_min_enabled(world)
        && !dialog_max_text(world).is_empty()
        && !dialog_min_text(world).is_empty()
    {
        set_flag(world, "acd.dialog.max_enabled", true);
        set_flag(world, "acd.dialog.min_enabled", true);
    }
    validate_dialog_limits(world, "value");
}

pub(super) fn set_suppress(world: &mut BddWorld, suppress: bool) {
    set_flag(world, "acd.dialog.suppress", suppress);
    recompute_dialog_readiness(world);
}

pub(super) fn set_name(world: &mut BddWorld, name: &str) {
    set_kv(world, "acd.dialog.name_text", name);
}

pub(super) fn acknowledge_warning(world: &mut BddWorld) {
    set_kv(world, "acd.dialog.warning", "");
    set_kv(world, "acd.drive.warning", "");
    set_kv(world, "acd.modify.warning", "");
}
