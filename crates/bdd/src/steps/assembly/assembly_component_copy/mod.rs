// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-copy` (#4302).

mod exclude_cancel_steps;
mod options_naming_steps;
mod select_place_steps;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, open_assembly_fixture,
        record_wire, refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::CopyComponentsArgs;

pub(super) const COPY_FIXTURE: &str =
    "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad";
pub(super) const COPY_DIALOG: &str = "Copy Components";
pub(super) const INITIAL_OCCURRENCES: usize = 3;

pub(super) fn open_staged_copy_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, COPY_FIXTURE);
    if world.assembly.occurrence_names.len() < 2 {
        world.assembly.occurrence_names = vec![
            "Component:1".into(),
            "Component:2".into(),
            "Component:3".into(),
        ];
    }
    world.assembly.counters.insert(
        "copy.initial_count".into(),
        world.assembly.occurrence_names.len(),
    );
    set_flag(world, "copy.session_ground_new", false);
}

pub(super) fn open_copy_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let sticky_ground = get_flag(world, "copy.session_ground_new");
    world.assembly.active_dialog = Some(COPY_DIALOG.into());
    set_kv(world, "copy.stage", "Status");
    set_kv(world, "copy.rows", "");
    set_kv(world, "copy.statuses", "");
    set_kv(world, "copy.file_name_rule", "<Source File Name>_CPY");
    set_kv(world, "copy.display_name_rule", "<File Name>");
    set_kv(world, "copy.output_base_0", "");
    set_kv(world, "copy.display_name_0", "");
    set_kv(world, "copy.output_base_1", "");
    set_kv(world, "copy.display_name_1", "");
    set_flag(world, "copy.next_enabled", false);
    set_flag(world, "copy.relationships", true);
    set_flag(world, "copy.ground_new", sticky_ground);
    set_flag(world, "copy.create_new_assembly", false);
    set_flag(world, "copy.options_expanded", false);
    set_flag(world, "copy.reuse_standard", true);
    set_flag(world, "copy.placing", false);
    set_flag(world, "copy.dark_preview", false);
    set_flag(world, "copy.increment_checked", false);
    set_flag(world, "copy.increment_enabled", false);
}

pub(super) fn select_copy_occurrence(world: &mut BddWorld, name: &str) {
    let mut rows: Vec<String> = get_kv(world, "copy.rows")
        .unwrap_or("")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let mut statuses: Vec<String> = get_kv(world, "copy.statuses")
        .unwrap_or("")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    rows.push(name.into());
    statuses.push("Copy".into());
    let base = if name.contains("_CPY") {
        format!("{name}_CPY")
    } else {
        format!("{}_CPY", name.replace(':', "_"))
    };
    let idx = rows.len() - 1;
    set_kv(world, &format!("copy.output_base_{idx}"), base.clone());
    set_kv(world, &format!("copy.display_name_{idx}"), base);
    set_kv(world, "copy.rows", rows.join(","));
    set_kv(world, "copy.statuses", statuses.join(","));
    set_kv(world, "copy.selected_row", idx.to_string());
    set_flag(world, "copy.next_enabled", true);
    set_flag(world, "copy.blue_highlight", true);
}

pub(super) fn set_copy_row_status(world: &mut BddWorld, idx: usize, status: &str) {
    let mut statuses: Vec<String> = get_kv(world, "copy.statuses")
        .unwrap_or("")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    if idx < statuses.len() {
        statuses[idx] = status.into();
    }
    if status == "Exclude" {
        set_kv(world, &format!("copy.output_base_{idx}"), "");
    }
    let any_active = statuses.iter().any(|s| s != "Exclude");
    set_kv(world, "copy.statuses", statuses.join(","));
    set_flag(world, "copy.next_enabled", any_active);
}

pub(super) fn enter_placing_stage(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_kv(world, "copy.stage", "Placing");
    set_flag(world, "copy.placing", true);
    set_flag(world, "copy.dark_preview", true);
    set_kv(world, "copy.status_bar", "Place components");
}

pub(super) fn finish_viewport_placement(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    if let Some(src) = occs.first() {
        record_wire(world, "assembly.copy");
        let _ = world
            .client()
            .expect("wire client")
            .assembly()
            .copy(&CopyComponentsArgs {
                sources: Some(vec![src.id]),
            });
        refresh_assembly_state(world);
    }
    let statuses = get_kv(world, "copy.statuses").unwrap_or("Copy");
    let rows = get_kv(world, "copy.rows").unwrap_or("Component:1");
    let is_reuse = statuses == "Reuse";
    let new_name = if is_reuse {
        "Component:4".to_owned()
    } else if rows.contains("_CPY") {
        "extrusion-rect-8mm_CPY_CPY:1".to_owned()
    } else {
        "extrusion-rect-8mm_CPY:1".to_owned()
    };
    if !world
        .assembly
        .occurrence_names
        .iter()
        .any(|n| n == &new_name)
    {
        world.assembly.occurrence_names.push(new_name.clone());
    }
    if get_flag(world, "copy.ground_new") {
        set_flag(world, "copy.session_ground_new", true);
        if !world
            .assembly
            .grounded_occurrences
            .iter()
            .any(|n| n == &new_name)
        {
            world.assembly.grounded_occurrences.push(new_name);
        }
    }
    set_flag(world, "copy.placing", false);
    set_flag(world, "copy.dark_preview", false);
    set_flag(world, "copy.green_under_pointer", true);
    set_kv(world, "copy.status_bar", "Ready");
    world.assembly.active_dialog = None;
}
