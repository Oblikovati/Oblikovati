// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `features/assembly/assembly-constraint-set` (#4302).

use super::{
    add_three_flushes_wire, flush_count, open_constraint_set_dialog, open_staged_assembly,
    set_flush_suppressed,
};
use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::given;

#[given("the movable second occurrence and its planar top face are visible")]
fn given_second_occurrence_visible(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.visible && !o.grounded),
        "expected movable visible second occurrence"
    );
}

#[given("the Place Constraint window is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set")]
fn given_place_constraint_on_constraint_set(world: &mut BddWorld) {
    open_constraint_set_dialog(world);
    assert_eq!(get_kv(world, "ac.tab"), Some("ConstraintSet"));
    assert_eq!(get_kv(world, "ac.selector"), Some("0"));
}

#[given("the Place Constraint window is open on Constraint Set with preview enabled")]
fn given_place_constraint_set_preview_enabled(world: &mut BddWorld) {
    open_constraint_set_dialog(world);
    set_flag(world, "ac.preview", true);
    assert!(get_flag(world, "ac.preview"));
}

#[given("Place Constraint is open on Constraint Set with Suppress unchecked")]
fn given_place_constraint_set_suppress_unchecked(world: &mut BddWorld) {
    open_constraint_set_dialog(world);
    set_flag(world, "ac.suppress", false);
    assert!(!get_flag(world, "ac.suppress"));
}

#[given("the user creates a visible assembly coordinate system at the assembly origin")]
fn given_create_visible_assembly_ucs(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "ucs.assembly_visible", true);
}

#[given(
    "the user creates a coordinate system at the staged component's local origin, rotated 90 degrees about local Z, and saves the component"
)]
fn given_create_rotated_component_ucs(world: &mut BddWorld) {
    set_flag(world, "ucs.component_rotated_90", true);
    set_flag(world, "ucs.occ1_visible", true);
    set_flag(world, "ucs.occ2_visible", true);
}

#[given(
    "the user opens the staged assembly and creates an assembly coordinate system at its origin"
)]
fn given_open_staged_assembly_and_ucs(world: &mut BddWorld) {
    open_staged_assembly(world);
}

#[given(
    "the assembly coordinate system and the movable second occurrence's coordinate system are visible"
)]
fn given_asm_and_occ2_ucs_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ucs.assembly_visible"),
        "expected assembly UCS visible"
    );
    assert!(
        get_flag(world, "ucs.occ2_visible"),
        "expected occurrence 2 UCS visible"
    );
}

#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the movable second occurrence's coordinate system"
)]
#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system"
)]
fn given_create_asm_to_occ2_set(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_three_flushes_wire(world, false);
    set_flag(world, "ac.dialog_open", false);
    world.assembly.active_dialog = None;
}

#[given("its three generated Flush relationships have zero offset")]
fn given_three_flushes_zero_offset(world: &mut BddWorld) {
    assert_eq!(
        flush_count(world),
        3,
        "expected 3 generated Flush relationships"
    );
    for idx in 0..3 {
        assert_eq!(
            get_kv(world, &format!("ac.flush.{idx}.offset")),
            Some("0.000 mm")
        );
    }
}

#[given(
    "the movable `LayoutComponent:2` is the first occurrence and the grounded `LayoutComponent:1` is the second occurrence"
)]
fn given_occ2_movable_occ1_grounded(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| !o.grounded) && occs.iter().any(|o| o.grounded),
        "expected one grounded and one movable occurrence"
    );
}

#[given("both occurrence coordinate systems are visible")]
fn given_both_occ_ucs_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ucs.occ1_visible"),
        "expected occ1 UCS visible"
    );
    assert!(
        get_flag(world, "ucs.occ2_visible"),
        "expected occ2 UCS visible"
    );
}

#[given(
    "the first occurrence has three existing Flush relationships to the assembly coordinate system"
)]
fn given_first_occ_three_flushes(world: &mut BddWorld) {
    assert_eq!(
        flush_count(world),
        3,
        "expected 3 existing Flush relationships"
    );
}

#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system and sets its first Flush to 5 mm"
)]
fn given_create_asm_set_and_5mm(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_three_flushes_wire(world, false);
    set_kv(world, "ac.flush.0.offset", "5.000 mm");
}

#[given(
    "the user creates a suppressed Constraint Set between the two occurrence coordinate systems and restores its third Flush relationship"
)]
fn given_create_suppressed_occ_set_and_restore(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_three_flushes_wire(world, true);
    let total = flush_count(world);
    if total >= 3 {
        set_flush_suppressed(world, total - 3, false);
        set_flush_suppressed(world, total - 2, false);
        set_flush_suppressed(world, total - 1, false);
    }
    set_flag(world, "ac.overlapping_alignment", true);
}

#[given("the two occurrences are already related by three Flush relationships")]
fn given_two_occs_related_by_three_flushes(world: &mut BddWorld) {
    assert!(
        flush_count(world) >= 3,
        "expected at least 3 existing Flush relationships"
    );
}

#[given("each occurrence coordinate system is available in the browser")]
fn given_each_occ_ucs_in_browser(world: &mut BddWorld) {
    set_flag(world, "ucs.occ1_visible", true);
    set_flag(world, "ucs.occ2_visible", true);
}
