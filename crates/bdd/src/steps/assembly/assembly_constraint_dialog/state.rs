// SPDX-License-Identifier: GPL-2.0-only
//! Black-box state accessors over `world.assembly` for `assembly-constraint-dialog`.

use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};

pub(super) fn parse_number(text: &str) -> Option<f64> {
    let token = text.split_whitespace().next()?;
    token.parse::<f64>().ok()
}

pub(super) fn format_with_unit(value: f64, unit: &str) -> String {
    match unit {
        "mm" => format!("{value:.3} mm"),
        "deg" => format!("{value:.3} deg"),
        "ul" => format!("{value:.3} ul"),
        _ => String::new(),
    }
}

pub(super) fn unit_for(tab: &str, type_index: u8) -> &'static str {
    match (tab, type_index) {
        ("Assembly", 0 | 2 | 3) => "mm",
        ("Assembly", 1) => "deg",
        ("Motion", 0) => "ul",
        ("Motion", 1) => "mm",
        _ => "none",
    }
}

pub(super) fn default_value_for(tab: &str, type_index: u8) -> &'static str {
    match (tab, type_index) {
        ("Assembly", 0 | 2 | 3) => "0.000 mm",
        ("Assembly", 1) => "0.000 deg",
        ("Motion", 0) => "1.000 ul",
        ("Motion", 1) => "1.000 mm",
        _ => "",
    }
}

pub(super) fn kind_for(tab: &str, type_index: u8, solution: u8) -> &'static str {
    match (tab, type_index, solution) {
        ("Assembly", 0, 0) => "Mate",
        ("Assembly", 0, _) => "Flush",
        ("Assembly", 1, _) => "Angle",
        ("Assembly", 2, _) => "Tangent",
        ("Assembly", 3, _) => "Insert",
        ("Assembly", 4, _) => "Symmetry",
        ("Motion", 0, _) => "Rotation",
        ("Motion", 1, _) => "RotationTranslation",
        ("Transitional", _, _) => "Transitional",
        _ => "ConstraintSet",
    }
}

pub(super) fn default_name_for(kind: &str) -> String {
    format!("{kind}:1")
}

pub(super) fn set_counter(world: &mut BddWorld, key: &str, val: usize) {
    world.assembly.counters.insert(key.into(), val);
}

pub(super) fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.assembly.counters.get(key).copied().unwrap_or(0)
}

// --- Dialog getters/setters ---

pub(super) fn dialog_open(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.open")
}

pub(super) fn dialog_mode(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.mode").unwrap_or("place")
}

pub(super) fn dialog_tab(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.tab").unwrap_or("Assembly")
}

pub(super) fn dialog_type(world: &BddWorld) -> u8 {
    get_counter(world, "acd.dialog.type") as u8
}

pub(super) fn dialog_solution(world: &BddWorld) -> u8 {
    get_counter(world, "acd.dialog.solution") as u8
}

pub(super) fn dialog_unit(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.unit").unwrap_or("mm")
}

pub(super) fn dialog_active_selector(world: &BddWorld) -> usize {
    get_counter(world, "acd.dialog.active_selector")
}

pub(super) fn dialog_value_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.value_text").unwrap_or("0.000 mm")
}

pub(super) fn dialog_max_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.max_text").unwrap_or("0.000 mm")
}

pub(super) fn dialog_min_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.min_text").unwrap_or("0.000 mm")
}

pub(super) fn dialog_name_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.name_text").unwrap_or("")
}

pub(super) fn dialog_status_prompt(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.status_prompt").unwrap_or("Select first geometry to constrain")
}

pub(super) fn dialog_ok_enabled(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.ok_enabled")
}

pub(super) fn dialog_apply_enabled(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.apply_enabled")
}

pub(super) fn dialog_expanded(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.expanded")
}

pub(super) fn dialog_multiselect(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.multiselect")
}

pub(super) fn dialog_suppress(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.suppress")
}

pub(super) fn dialog_use_resting(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.use_resting")
}

pub(super) fn dialog_max_enabled(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.max_enabled")
}

pub(super) fn dialog_min_enabled(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.min_enabled")
}

pub(super) fn dialog_first_ref(world: &BddWorld) -> Option<&str> {
    get_kv(world, "acd.dialog.first_ref").filter(|s| !s.is_empty())
}

pub(super) fn dialog_second_count(world: &BddWorld) -> usize {
    get_counter(world, "acd.dialog.second_count")
}

pub(super) fn dialog_second_kind(world: &BddWorld) -> &str {
    get_kv(world, "acd.dialog.second_kind").unwrap_or("")
}

pub(super) fn dialog_third_ref(world: &BddWorld) -> Option<&str> {
    get_kv(world, "acd.dialog.third_ref").filter(|s| !s.is_empty())
}

pub(super) fn dialog_third_offset(world: &BddWorld) -> f64 {
    get_kv(world, "acd.dialog.third_offset")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0)
}

pub(super) fn dialog_preview_active(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.preview_active")
}

pub(super) fn dialog_translucent_preview(world: &BddWorld) -> bool {
    get_flag(world, "acd.dialog.translucent_preview")
}

pub(super) fn dialog_warning(world: &BddWorld) -> Option<&str> {
    get_kv(world, "acd.dialog.warning").filter(|s| !s.is_empty())
}

// --- Relationship getters/setters ---

pub(super) fn last_rel_kind(world: &BddWorld) -> Option<&str> {
    get_kv(world, "acd.rel.last_kind").filter(|s| !s.is_empty())
}

pub(super) fn rel_exists(world: &BddWorld, kind: &str) -> bool {
    get_flag(world, &format!("acd.rel.{kind}.exists"))
}

pub(super) fn rel_offset(world: &BddWorld, kind: &str) -> f64 {
    get_kv(world, &format!("acd.rel.{kind}.offset"))
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0)
}

pub(super) fn rel_name<'a>(world: &'a BddWorld, kind: &str) -> &'a str {
    get_kv(world, &format!("acd.rel.{kind}.name")).unwrap_or("")
}

pub(super) fn rel_flag(world: &BddWorld, kind: &str, field: &str) -> bool {
    get_flag(world, &format!("acd.rel.{kind}.{field}"))
}

pub(super) fn set_rel_flag(world: &mut BddWorld, kind: &str, field: &str, val: bool) {
    set_flag(world, &format!("acd.rel.{kind}.{field}"), val);
}

pub(super) fn rel_kv<'a>(world: &'a BddWorld, kind: &str, field: &str) -> Option<&'a str> {
    get_kv(world, &format!("acd.rel.{kind}.{field}")).filter(|s| !s.is_empty())
}

pub(super) fn set_rel_kv(world: &mut BddWorld, kind: &str, field: &str, val: impl Into<String>) {
    set_kv(world, &format!("acd.rel.{kind}.{field}"), val);
}

pub(super) fn rel_solution(world: &BddWorld, kind: &str) -> u8 {
    get_counter(world, &format!("acd.rel.{kind}.solution")) as u8
}

pub(super) fn rel_wire_id(world: &BddWorld, kind: &str) -> Option<u64> {
    rel_kv(world, kind, "wire_id").and_then(|s| s.parse::<u64>().ok())
}

pub(super) fn any_relationship_exists(world: &BddWorld) -> bool {
    !world.assembly.relationship_names.is_empty() || last_rel_kind(world).is_some()
}

pub(super) fn clear_highlights(world: &mut BddWorld) {
    set_counter(world, "acd.highlights.count", 0);
    set_counter(world, "acd.highlights.planes", 0);
    set_flag(world, "acd.preview.has_transform", false);
}

// --- Conflict / Drive / Modify / Recover getters ---

pub(super) fn conflict_open(world: &BddWorld) -> bool {
    get_flag(world, "acd.conflict.open")
}

pub(super) fn conflict_kind(world: &BddWorld) -> &str {
    get_kv(world, "acd.conflict.kind").unwrap_or("single")
}

pub(super) fn drive_open(world: &BddWorld) -> bool {
    get_flag(world, "acd.drive.open")
}

pub(super) fn drive_position(world: &BddWorld) -> f64 {
    get_kv(world, "acd.drive.position")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0)
}

pub(super) fn drive_start_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.drive.start").unwrap_or("0.000 mm")
}

pub(super) fn drive_end_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.drive.end").unwrap_or("10.000 mm")
}

pub(super) fn drive_warning(world: &BddWorld) -> Option<&str> {
    get_kv(world, "acd.drive.warning").filter(|s| !s.is_empty())
}

pub(super) fn modify_open(world: &BddWorld) -> bool {
    get_flag(world, "acd.modify.open")
}

pub(super) fn modify_text(world: &BddWorld) -> &str {
    get_kv(world, "acd.modify.text").unwrap_or("")
}

pub(super) fn recover_open(world: &BddWorld) -> bool {
    get_flag(world, "acd.recover.open")
}

pub(super) fn recover_stage(world: &BddWorld) -> &str {
    get_kv(world, "acd.recover.stage").unwrap_or("identify")
}
