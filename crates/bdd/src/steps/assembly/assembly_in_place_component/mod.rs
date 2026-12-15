// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-in-place-component` (#4302).

mod given_steps;
mod then_props_bom_steps;
mod then_steps;
mod when_steps;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, record_wire, refresh_assembly_state, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddVirtualArgs;

pub(super) const BLANK_ASSEMBLY_FIXTURE: &str = "fixtures/cad/blank-metric-assembly.oad";
pub(super) const CREATE_DIALOG: &str = "Create In-Place Component";

pub(super) fn open_create_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let sticky_plane = if get_kv(world, "inplace.plane_constraint_configured").is_some() {
        get_flag(world, "inplace.plane_constraint")
    } else {
        true
    };
    world.assembly.active_dialog = Some(CREATE_DIALOG.into());
    set_kv(world, "inplace.new_name", "Part1");
    set_kv(world, "inplace.saved_part_name", "Part1");
    set_kv(world, "inplace.template", "Metric/Standard (mm).opd");
    set_kv(world, "inplace.bom_structure", "Normal");
    set_flag(world, "inplace.virtual", false);
    set_flag(world, "inplace.plane_constraint", sticky_plane);
    set_flag(world, "inplace.empty_name_warning", false);
    set_flag(world, "inplace.awaiting_plane", false);
    world.assembly.counters.insert(
        "inplace.last_count".into(),
        world.assembly.occurrence_names.len(),
    );
}

pub(super) fn create_virtual_component(
    world: &mut BddWorld,
    name: &str,
    bom_structure: Option<&str>,
) {
    ensure_assembly_document(world);
    record_wire(world, "assembly.addVirtual");
    let _ = world
        .client()
        .expect("wire client")
        .assembly()
        .add_virtual(&AddVirtualArgs {
            name: name.into(),
            ..Default::default()
        });
    refresh_assembly_state(world);
    let occ_name = format!("{name}:1");
    if !world
        .assembly
        .occurrence_names
        .iter()
        .any(|n| n == &occ_name)
    {
        world.assembly.occurrence_names.push(occ_name.clone());
    }
    set_kv(world, "inplace.last_created", occ_name);
    set_kv(world, "inplace.virtual_part_number", name);
    set_kv(
        world,
        "inplace.bom_default",
        bom_structure.unwrap_or("Normal"),
    );
    set_kv(world, "inplace.bom_override", "");
    set_flag(world, "inplace.has_virtual", true);
    world.assembly.active_dialog = None;
}

pub(super) fn pick_assembly_xy_plane(world: &mut BddWorld) {
    let base = get_kv(world, "inplace.new_name")
        .filter(|s| !s.is_empty())
        .unwrap_or("InPlacePart")
        .to_owned();
    let occ = format!("{base}:1");
    if !world.assembly.occurrence_names.iter().any(|n| n == &occ) {
        world.assembly.occurrence_names.push(occ.clone());
    }
    let tpl = get_kv(world, "inplace.template").unwrap_or("Standard (mm)");
    let kind = if tpl.contains("Assembly") {
        "Assembly"
    } else if tpl.contains("Sheet Metal") {
        "SheetMetal"
    } else {
        "Part"
    };
    set_kv(world, "inplace.last_created", occ);
    set_kv(world, "inplace.editing_kind", kind);
    set_flag(world, "inplace.editing_active", true);
    set_flag(world, "inplace.awaiting_plane", false);
    let constrained = get_flag(world, "inplace.plane_constraint");
    set_flag(
        world,
        "inplace.last_has_flush",
        constrained && kind != "Assembly",
    );
}

pub(super) fn choose_return(world: &mut BddWorld) {
    set_flag(world, "inplace.editing_active", false);
    set_kv(world, "inplace.editing_kind", "");
    set_kv(world, "inplace.status_bar", "Ready");
}
