// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-constraint-set` (#4302).

mod steps_given;
mod steps_then;
mod steps_when;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, list_occurrences, open_assembly_fixture, record_wire,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddFlushArgs, ConstraintGeomRef},
};

pub(super) fn flush_count(world: &BddWorld) -> usize {
    world
        .assembly
        .counters
        .get("ac.flush_count")
        .copied()
        .unwrap_or(0)
}

pub(super) fn set_flush_suppressed(world: &mut BddWorld, idx: usize, suppressed: bool) {
    set_flag(world, &format!("ac.flush.{idx}.suppressed"), suppressed);
}

pub(super) fn is_flush_suppressed(world: &BddWorld, idx: usize) -> bool {
    get_flag(world, &format!("ac.flush.{idx}.suppressed"))
}

pub(super) fn open_constraint_set_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = Some("Place Constraint".into());
    set_flag(world, "ac.dialog_open", true);
    set_flag(world, "ac.conflict_open", false);
    set_kv(world, "ac.mode", "Place");
    set_kv(world, "ac.tab", "ConstraintSet");
    set_kv(world, "ac.selector", "0");
    set_kv(world, "ac.prompt", "Select first geometry to constrain");
    set_flag(world, "ac.ok_enabled", false);
    set_flag(world, "ac.apply_enabled", false);
    set_flag(world, "ac.preview_active", false);
    set_kv(world, "ac.first_ref", "");
    set_kv(world, "ac.second_ref", "");
}

pub(super) fn add_three_flushes_wire(world: &mut BddWorld, suppressed: bool) {
    let occs = list_occurrences(world);
    let a = occs.first().map(|o| o.id).unwrap_or(1);
    let b = occs.get(1).map(|o| o.id).unwrap_or(2);
    let start = flush_count(world);
    for (offset_idx, plane) in ["XY Plane", "YZ Plane", "XZ Plane"].iter().enumerate() {
        record_wire(world, "assemblyConstraints.addFlush");
        if let Ok(client) = world.client() {
            let _ = client.assembly_constraints().add_flush(&AddFlushArgs {
                a: ConstraintGeomRef {
                    occurrence: a,
                    entity: (*plane).to_owned(),
                },
                b: ConstraintGeomRef {
                    occurrence: b,
                    entity: (*plane).to_owned(),
                },
                offset: 0.0,
            });
        }
        let idx = start + offset_idx;
        world
            .assembly
            .relationship_names
            .push(format!("Flush:{}", idx + 1));
        set_flush_suppressed(world, idx, suppressed);
        set_kv(world, &format!("ac.flush.{idx}.offset"), "0.000 mm");
    }
    if let Ok(client) = world.client() {
        let _ = client.assembly_constraints().list(&EmptyObject::default());
    }
    world
        .assembly
        .counters
        .insert("ac.flush_count".into(), start + 3);
}

pub(super) fn open_staged_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    set_flag(world, "ucs.assembly_visible", true);
    set_flag(world, "ucs.occ1_visible", true);
    set_flag(world, "ucs.occ2_visible", true);
}

pub(super) fn pick_ucs_ref(world: &mut BddWorld, ref_name: &str) {
    let first_is_empty = world
        .assembly
        .kv
        .get("ac.first_ref")
        .is_none_or(String::is_empty);
    set_flag(world, "ac.ucs_highlighted", true);
    if first_is_empty {
        set_kv(world, "ac.first_ref", ref_name);
        set_kv(world, "ac.selector", "1");
        set_flag(world, "ac.ok_enabled", false);
        set_flag(world, "ac.apply_enabled", false);
    } else {
        set_kv(world, "ac.second_ref", ref_name);
        set_flag(world, "ac.ok_enabled", true);
        set_flag(world, "ac.apply_enabled", true);
        if get_flag(world, "ac.preview") && !get_flag(world, "ac.suppress") {
            set_flag(world, "ac.preview_active", true);
        }
    }
}
