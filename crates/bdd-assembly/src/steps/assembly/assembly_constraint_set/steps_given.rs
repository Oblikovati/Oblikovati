// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `features/assembly/assembly-constraint-set` (#4302).

use super::{
    add_three_flushes_between_wire, add_three_flushes_wire, create_ucs_in_staged_component,
    enter_text_in_widget, list_flushes, open_constraint_set_dialog, open_flush_edit_at,
    sync_relationships, toggle_flush_suppress_menu,
};
use crate::{
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, wait_for_widget,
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
        "expected movable visible second occurrence in {occs:?}"
    );
}

#[given("the Place Constraint window is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set")]
fn given_place_constraint_on_constraint_set(world: &mut BddWorld) {
    open_constraint_set_dialog(world);
    wait_for_widget(world, "1");
}

#[given("the Place Constraint window is open on Constraint Set with preview enabled")]
fn given_place_constraint_set_preview_enabled(world: &mut BddWorld) {
    open_constraint_set_dialog(world);
    let preview = wait_for_widget(world, "Preview");
    assert!(preview.enabled, "expected Preview control enabled");
}

#[given("Place Constraint is open on Constraint Set with Suppress unchecked")]
fn given_place_constraint_set_suppress_unchecked(world: &mut BddWorld) {
    open_constraint_set_dialog(world);
    let suppress = wait_for_widget(world, "Suppress");
    assert!(suppress.enabled, "expected Suppress control enabled");
}

#[given("the user creates a visible assembly coordinate system at the assembly origin")]
fn given_create_visible_assembly_ucs(world: &mut BddWorld) {
    ensure_assembly_document(world);
    super::place_assembly_ucs_live(world);
}

#[given(
    "the user creates a coordinate system at the staged component's local origin, rotated 90 degrees about local Z, and saves the component"
)]
fn given_create_rotated_component_ucs(world: &mut BddWorld) {
    create_ucs_in_staged_component(world);
}

#[given(
    "the user opens the staged assembly and creates an assembly coordinate system at its origin"
)]
fn given_open_staged_assembly_and_ucs(world: &mut BddWorld) {
    ensure_assembly_document(world);
    super::place_assembly_ucs_live(world);
}

#[given(
    "the assembly coordinate system and the movable second occurrence's coordinate system are visible"
)]
fn given_asm_and_occ2_ucs_visible(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.visible && !o.grounded),
        "expected visible movable second occurrence"
    );
    wait_for_widget(world, "UCS1");
}

#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the movable second occurrence's coordinate system"
)]
#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system"
)]
fn given_create_asm_to_occ2_set(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_three_flushes_wire(world);
    world.assembly.active_dialog = None;
}

#[given("its three generated Flush relationships have zero offset")]
fn given_three_flushes_zero_offset(world: &mut BddWorld) {
    let flushes = list_flushes(world);
    assert_eq!(
        flushes.len(),
        3,
        "expected 3 generated Flush relationships, got {}",
        flushes.len()
    );
    for flush in &flushes {
        assert!(
            flush.value.abs() < 1e-6,
            "expected zero offset on {}, got {}",
            flush.name,
            flush.value
        );
    }
}

#[given(
    "the movable `LayoutComponent:2` is the first occurrence and the grounded `LayoutComponent:1` is the second occurrence"
)]
fn given_occ2_movable_occ1_grounded(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let grounded = occs
        .iter()
        .find(|o| o.grounded)
        .unwrap_or_else(|| panic!("expected grounded occurrence in {occs:?}"));
    assert!(
        occs.iter().any(|o| !o.grounded),
        "expected movable occurrence in {occs:?}"
    );
    // Stage the grounded reference at z = 5 mm (0.5 cm) so the @fixture_variation
    // 5 mm Assembly-to-LayoutComponent:2 XY Flush is geometrically consistent with
    // the subsequent 0 mm occurrence-to-occurrence UCS Constraint Set.
    let mut transform = grounded.transform;
    transform.cells[11] = 0.5;
    world
        .client()
        .expect("wire client")
        .assembly()
        .transform(&oblikovati_api::wire::TransformOccurrenceArgs {
            id: grounded.id,
            transform,
        })
        .expect("stage grounded occurrence at z = 5 mm");
    sync_relationships(world);
}

#[given("both occurrence coordinate systems are visible")]
fn given_both_occ_ucs_visible(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 2 && occs.iter().all(|o| o.visible),
        "expected both occurrences visible in {occs:?}"
    );
    wait_for_widget(world, "UCS1");
}

#[given(
    "the first occurrence has three existing Flush relationships to the assembly coordinate system"
)]
fn given_first_occ_three_flushes(world: &mut BddWorld) {
    let flushes = list_flushes(world);
    assert_eq!(
        flushes.len(),
        3,
        "expected 3 existing Flush relationships, got {}",
        flushes.len()
    );
}

#[given("the user sets the first generated Flush to a 5 mm offset")]
#[given("the user sets the first of those Flush relationships to a 5 mm offset")]
fn given_set_first_flush_5mm(world: &mut BddWorld) {
    open_flush_edit_at(world, 0);
    enter_text_in_widget(world, "Offset", "5 mm");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    sync_relationships(world);
}

#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system and sets its first Flush to 5 mm"
)]
fn given_create_asm_set_and_5mm(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_three_flushes_wire(world);
    open_flush_edit_at(world, 0);
    enter_text_in_widget(world, "Offset", "5 mm");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    sync_relationships(world);
}

#[given(
    "the user creates a suppressed Constraint Set between the two occurrence coordinate systems and restores its third Flush relationship"
)]
fn given_create_suppressed_occ_set_and_restore(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let movable = occs
        .iter()
        .find(|o| !o.grounded)
        .expect("movable occurrence")
        .id;
    let grounded = occs
        .iter()
        .find(|o| o.grounded)
        .expect("grounded occurrence")
        .id;
    add_three_flushes_between_wire(world, movable, grounded);
    let last_idx = list_flushes(world)
        .len()
        .checked_sub(1)
        .expect("expected generated Flush relationships");
    toggle_flush_suppress_menu(world, last_idx);
}

#[given("the two occurrences are already related by three Flush relationships")]
fn given_two_occs_related_by_three_flushes(world: &mut BddWorld) {
    let flushes = list_flushes(world);
    assert!(
        flushes.len() >= 3,
        "expected at least 3 existing Flush relationships, got {}",
        flushes.len()
    );
}

#[given("each occurrence coordinate system is available in the browser")]
fn given_each_occ_ucs_in_browser(world: &mut BddWorld) {
    ensure_assembly_document(world);
    wait_for_widget(world, "UCS1");
}
