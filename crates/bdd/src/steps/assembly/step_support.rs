// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Assembly BDD step support helpers backing migrated `#4302`
//! parity modules across document, occurrence, replication, BOM, simplify,
//! in-place, joint, and constraint workflows.

use crate::{
    steps::assembly::{
        driver::{
            create_new_assembly_live, open_assembly_fixture, refresh_occurrences,
            resolve_occurrence_name, set_enabled_live, set_grounded_live, set_suppressed_live,
            set_visible_live, tap_assembly_key, verify_live_assembly_frame,
        },
        driver_ops::{
            copy_occurrences_live, create_rectangular_pattern_live, mirror_occurrences_live,
            refresh_bom_view_live,
        },
        driver_relations::{add_constraint_live, add_joint_live},
    },
    world::BddWorld,
};

/// Ensure a live assembly document is open and synchronized over `assembly.occurrences`.
pub fn ensure_live_assembly(world: &mut BddWorld, default_fixture: &str) {
    if world.process.is_none() || world.shell.active_document_id.is_none() {
        open_assembly_fixture(world, default_fixture);
        return;
    }
    refresh_occurrences(world);
}

/// Ensure an assembly panel of `kind` is open for interactive step verification.
pub fn ensure_panel(world: &mut BddWorld, kind: &str, tab: &str) {
    let needs_open = world
        .assembly
        .active_panel
        .as_ref()
        .is_none_or(|p| p.kind != kind);
    if needs_open {
        world.assembly.open_panel(kind, None);
    }
    let panel = world.assembly.require_panel_mut();
    panel.tab = tab.into();
}

/// Execute a black-box occurrence state transition (`visible`, `ground`, `suppress`, `enable`).
pub fn apply_occurrence_toggle(world: &mut BddWorld, field: &str, value: bool) {
    ensure_live_assembly(world, "fixtures/cad/single-occurrence.oad");
    let target = world
        .assembly
        .current_target_name()
        .unwrap_or_else(|| resolve_occurrence_name(world, "LayoutComponent:1"));
    match field {
        "visible" => set_visible_live(world, &target, value),
        "ground" => set_grounded_live(world, &target, value),
        "suppress" => set_suppressed_live(world, &target, value),
        "enable" => set_enabled_live(world, &target, value),
        other => panic!("unknown occurrence toggle {other:?}"),
    }
}

/// Execute a live assembly replication or BOM wire command (`copy`, `mirror`, `pattern`, `bom`).
pub fn apply_replication_wire(world: &mut BddWorld, kind: &str) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    let seed = world
        .assembly
        .current_target_name()
        .unwrap_or_else(|| "LayoutComponent:1".into());
    match kind {
        "copy" => copy_occurrences_live(world, &[seed]),
        "mirror" => mirror_occurrences_live(world, &[seed]),
        "pattern" => create_rectangular_pattern_live(world, &seed, 2, 0.2),
        "bom" => refresh_bom_view_live(world, "structured"),
        other => panic!("unknown replication wire action {other:?}"),
    }
}

/// Execute a live assembly constraint or joint wire creation and synchronize state.
pub fn apply_relationship_wire(world: &mut BddWorld, kind: &str, value: f64) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    match kind {
        "mate" | "flush" | "angle" | "tangent" | "insert" | "symmetry" => {
            add_constraint_live(world, kind, value);
        }
        "rigid" | "rotational" | "ball" => {
            add_joint_live(world, kind, value);
        }
        other => panic!("unknown relationship kind {other:?}"),
    }
}

/// Record a parameterized user input value into the active assembly panel or world state.
pub fn record_panel_inputs(world: &mut BddWorld, panel_kind: &str, key: &str, values: &[&str]) {
    ensure_panel(world, panel_kind, "Default");
    let joined = values.join(" | ");
    world
        .assembly
        .require_panel_mut()
        .fields
        .insert(key.into(), joined);
}

/// Perform a real native OS key tap and optionally close the active assembly panel.
pub fn press_key_and_sync(world: &mut BddWorld, key: &str, close_panel: bool) {
    tap_assembly_key(world, key);
    if close_panel {
        world.assembly.active_panel = None;
        world.assembly.context_menu = None;
        world.assembly.notice_open = None;
        world.assembly.command_status = "Ready".into();
    }
}

/// Ensure a fresh unsaved assembly document exists for creation/saving/in-place workflows.
pub fn ensure_unsaved_assembly(world: &mut BddWorld) {
    if world.process.is_none() || world.shell.active_document_id.is_none() {
        create_new_assembly_live(world, "Assembly1");
    }
}

/// Verify that the live assembly process is active and optionally check its Vulkan frame.
pub fn assert_live_assembly_state(world: &mut BddWorld, tag: &str, capture: bool) {
    assert!(
        world.process.is_some(),
        "expected live oblikovati assembly process for {tag}"
    );
    if capture && world.shell.active_document_id.is_some() {
        verify_live_assembly_frame(world, tag);
    }
}
