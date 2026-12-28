// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `assembly/assembly-constraint-dialog`.

use super::{
    actions::{
        TargetGeom, open_edit_last, open_place_on, pick_viewport_geom, set_expanded,
        set_multiselect,
    },
    actions_drive::{click_context_item_for, create_origin_constraint, open_drive_last},
    state::{any_relationship_exists, require_constraint_by_kind},
    wire_ops::{
        commit_constraint_wire, open_curved_unique, open_insert_openings, open_rigid_separated,
        open_two_ungrounded,
    },
};
use crate::steps::assembly::geometry_refs::{CURVED_FACE, FACING_SIDE, OPENING_EDGE};
use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, find_occ, list_occurrences, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::given;

#[given("no assembly geometry is selected")]
#[given("no geometry has been selected for the constraint")]
fn given_no_geometry_selected(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        !list_occurrences(world).is_empty(),
        "expected assembly document with occurrences"
    );
}

#[given("the assembly Origin branch is expanded in the model browser")]
#[given("an ungrounded component occurrence and the assembly each have an expanded Origin branch")]
#[given("the assembly and component Origin branches are expanded")]
#[given("the assembly and an ungrounded occurrence have expanded Origin branches")]
fn given_origin_branches_expanded(world: &mut BddWorld) {
    ensure_assembly_document(world);
    wait_for_widget(world, "Origin");
}

#[given("its Relationships branch is expanded")]
#[given("the relationship is listed in the expanded Relationships branch")]
#[given("the relationship is listed under Relationships and beneath its component occurrence")]
#[given("the relationship is listed under the expanded Relationships branch")]
#[given("its relationship entries are visible under both connected occurrences")]
#[given("both connected occurrence relationship entries are visible in the browser")]
fn given_relationship_listed_in_browser(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        any_relationship_exists(world),
        "expected at least one assembly relationship in wire state"
    );
    wait_for_widget(world, "Relationships");
}

#[given("Bore:1 is grounded and Bore:2 is movable, with both circular openings visible")]
fn given_bores_grounded_and_movable(world: &mut BddWorld) {
    let bore1 = find_occ(world, "Bore:1");
    let bore2 = find_occ(world, "Bore:2");
    assert!(
        bore1.grounded && bore1.visible,
        "expected Bore:1 grounded and visible"
    );
    assert!(
        !bore2.grounded && bore2.visible,
        "expected Bore:2 movable and visible"
    );
}

#[given(
    "the curved face on the movable Component:2 and a planar face on grounded Component:1 are visible"
)]
#[given("it has a selectable curved face and a selectable face on another occurrence")]
#[given("it contains two visible occurrences with the captured selectable curved references")]
#[given("the facing planar sides of the grounded first and movable second occurrences are visible")]
fn given_two_visible_occurrences(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 2 && occs.iter().all(|o| o.visible),
        "expected at least two visible occurrences, got {occs:?}"
    );
}

#[given("the Tangent relationship is listed under Relationships")]
fn given_tangent_listed(world: &mut BddWorld) {
    let info = require_constraint_by_kind(world, "Tangent");
    wait_for_widget(world, &info.name);
}

#[given("one occurrence's Symmetry entry is visible in the browser")]
fn given_symmetry_listed(world: &mut BddWorld) {
    let info = require_constraint_by_kind(world, "Symmetry");
    wait_for_widget(world, &info.name);
}

#[given("the first geometry selector is active")]
#[given("the first solution is selected")]
fn given_first_selector_or_solution_active(world: &mut BddWorld) {
    wait_for_widget(world, "Place Constraint");
    wait_for_widget(world, "1");
}

#[given(
    "a disposable copy of the native assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active"
)]
#[given("a disposable native assembly has an ungrounded occurrence with expanded Origin branches")]
#[given("a disposable native assembly has its Origin branch expanded")]
fn given_two_ungrounded(world: &mut BddWorld) {
    open_two_ungrounded(world);
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative `extrusion/extrusion-rect-8mm.opd` component available"
)]
#[given(
    "a disposable native assembly contains visible solid occurrences with selectable planar faces"
)]
#[given("a disposable native assembly contains visible solid occurrences with planar faces")]
#[given("a disposable native assembly contains a visible rectangular solid occurrence")]
fn given_rigid_separated(world: &mut BddWorld) {
    open_rigid_separated(world);
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-insert-through-hole-candidate/insert-openings-relative.oad` is open with its relative `hole/hole1-through-unique-candidate.opd` component available"
)]
fn given_insert_openings(world: &mut BddWorld) {
    open_insert_openings(world);
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad` is open with its native components staged at their relative paths"
)]
fn given_curved_unique(world: &mut BddWorld) {
    open_curved_unique(world);
}

#[given("a disposable native assembly reproduces the captured axis-constraint conflict state")]
#[given("a disposable native assembly reproduces the captured symmetry-constraint conflict state")]
#[given("an assembly has the captured solid-face configuration and existing relationships")]
fn given_rigid_conflict_state(world: &mut BddWorld) {
    open_rigid_separated(world);
    super::wire_ops::add_rigid_joint_wire(world, 5.0);
}

#[given("a disposable native assembly has the captured conflicting relationship state")]
fn given_curved_conflict_state(world: &mut BddWorld) {
    open_curved_unique(world);
    super::wire_ops::add_rigid_joint_wire(world, 1.0);
}

#[given("a disposable native assembly has the captured Tangent drive solver state")]
fn given_tangent_drive_state(world: &mut BddWorld) {
    open_curved_unique(world);
    create_origin_constraint(world, "Flush", 1, "YZ Plane", 0.0);
    create_origin_constraint(world, "Flush", 1, "XZ Plane", 0.0);
}

#[given(
    "a disposable native assembly reproduces the captured warning-marked Transitional constraint"
)]
fn given_warning_transitional(world: &mut BddWorld) {
    given_curved_conflict_state(world);
    open_place_on(world, "Transitional", 0, 0);
    pick_viewport_geom(world, 0, TargetGeom::CurvedFace);
    pick_viewport_geom(world, 1, TargetGeom::CurvedFace);
    super::actions::accept_dialog(world);
    wait_for_widget(world, "Assembly Solver Warning");
    super::actions::conflict_choice(world, "accept");
}

#[given(
    "a disposable native assembly reproduces the captured suppressed Transitional constraint with two opening references"
)]
fn given_suppressed_transitional(world: &mut BddWorld) {
    given_warning_transitional(world);
    click_context_item_for(world, "Transitional", "Suppress");
}

#[given("its Edit Constraint window is open with Suppress checked")]
fn given_edit_open_suppressed(world: &mut BddWorld) {
    open_edit_last(world);
    wait_for_widget(world, "Suppress");
}

#[given("the Place Constraint dialog is open on the Assembly tab")]
#[given("the Place Constraint dialog is open")]
#[given("the Place Constraint dialog is open on the first Assembly type")]
#[given("the Place Constraint dialog is open on the first Assembly type with zero Offset")]
#[given(
    "the Place Constraint dialog is open on the first Assembly type with zero Offset and the first solution selected"
)]
#[given("Place Constraint is open on the first Assembly type")]
fn given_place_open_default(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 0);
}

#[given("the Place Constraint dialog is open in compact form")]
fn given_place_open_compact(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 0);
    set_expanded(world, false);
}

#[given("the Place Constraint dialog is open on the Angle type with the first solution selected")]
fn given_place_open_angle_first(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 1, 0);
}

#[given("Place Constraint is open on the third Assembly type")]
fn given_place_open_tangent_first(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 2, 0);
}

#[given("Place Constraint is open on the third Assembly type with its second solution selected")]
fn given_place_open_tangent_second(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 2, 1);
}

#[given(
    "Place Constraint is open on the fourth Assembly type with its first solution selected and zero Offset"
)]
#[given("Place Constraint is open on the fourth Assembly type with the first solution selected")]
fn given_place_open_insert_first(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 3, 0);
}

#[given("Place Constraint is open on the fifth Assembly type with the first solution selected")]
fn given_place_open_symmetry_first(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 4, 0);
}

#[given("Place Constraint is open on the first Motion type")]
fn given_place_open_motion_first(world: &mut BddWorld) {
    open_place_on(world, "Motion", 0, 0);
}

#[given("Place Constraint is open on the second Motion type with its first solution selected")]
fn given_place_open_motion_second(world: &mut BddWorld) {
    open_place_on(world, "Motion", 1, 0);
}

#[given("Place Constraint is open on the Transitional tab with selector 1 active")]
fn given_place_open_transitional(world: &mut BddWorld) {
    open_place_on(world, "Transitional", 0, 0);
}

#[given("Place Constraint contains one first face and two second faces in Multiselect mode")]
fn given_place_multiselect_two_faces(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 0);
    pick_viewport_geom(world, 0, TargetGeom::PlanarFace);
    set_multiselect(world, true);
    pick_viewport_geom(world, 1, TargetGeom::PlanarFace);
    pick_viewport_geom(world, 1, TargetGeom::AlternatePlanarFace);
}

#[given("a planar face has been accepted as the first reference")]
fn given_planar_face_first_ref(world: &mut BddWorld) {
    pick_viewport_geom(world, 0, TargetGeom::PlanarFace);
}

#[given(
    "the user creates a zero-offset Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_zero_flush(world: &mut BddWorld) {
    create_origin_constraint(world, "Flush", 1, "YZ Plane", 0.0);
}

#[given(
    "the user creates a zero-offset Mate between the assembly XZ plane and the movable second occurrence's XZ plane"
)]
fn given_create_zero_mate(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 0);
    super::actions::pick_browser_reference(world, "XZ Plane");
    super::actions::pick_occurrence_origin_ref(world, "XZ Plane");
    super::actions::accept_dialog(world);
}

#[given(
    "the user creates a 15 mm Flush between the assembly YZ plane and that occurrence's YZ plane"
)]
fn given_create_15mm_flush(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 0, 1);
    super::actions::pick_browser_reference(world, "YZ Plane");
    super::actions::pick_occurrence_origin_ref(world, "YZ Plane");
    super::actions::set_value_text(world, "15 mm");
    super::actions::accept_dialog(world);
}

#[given(
    "the user creates an unsuppressed Flush with a 5 mm offset between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
#[given(
    "the user creates an active Flush with a 5 mm offset between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_5mm_flush(world: &mut BddWorld) {
    create_origin_constraint(world, "Flush", 1, "YZ Plane", 5.0);
}

#[given("the user suppresses both relationships")]
fn given_suppress_both(world: &mut BddWorld) {
    click_context_item_for(world, "Mate", "Suppress");
    click_context_item_for(world, "Flush", "Suppress");
}

#[given("the Drive dialog is open with Start 5 mm, End 15 mm and Start/End repetition")]
fn given_drive_open_5_15(world: &mut BddWorld) {
    open_drive_last(world);
}

#[given(
    "the user creates an Insert between the opening edges of Bore:1 and Bore:2 with the first solution and zero offset"
)]
fn given_create_insert_sol1_zero(world: &mut BddWorld) {
    commit_constraint_wire(world, "Insert", 0, 0.0, OPENING_EDGE, OPENING_EDGE, "");
}

#[given(
    "the user creates an Insert between the opening edges of Bore:1 and Bore:2 with the second solution and a 5 mm offset"
)]
#[given(
    "the user creates an unsuppressed Insert between the opening edges of Bore:1 and Bore:2 with the second solution and a 5 mm offset"
)]
fn given_create_insert_sol2_5mm(world: &mut BddWorld) {
    commit_constraint_wire(world, "Insert", 1, 5.0, OPENING_EDGE, OPENING_EDGE, "");
}

#[given(
    "the user creates a Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and zero offset"
)]
#[given("it contains a Tangent relationship using its second solution and zero offset")]
fn given_create_tangent_zero(world: &mut BddWorld) {
    commit_constraint_wire(world, "Tangent", 1, 0.0, FACING_SIDE, CURVED_FACE, "");
}

#[given(
    "the user creates a Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and a 5 mm offset"
)]
#[given(
    "the user creates an unsuppressed Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and a 5 mm offset"
)]
#[given("its Tangent relationship has a 5 mm offset")]
fn given_create_tangent_5mm(world: &mut BddWorld) {
    commit_constraint_wire(world, "Tangent", 1, 5.0, FACING_SIDE, CURVED_FACE, "");
    open_edit_last(world);
    super::actions::set_value_text(world, "5 mm");
    super::actions::accept_dialog(world);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    while std::time::Instant::now() < deadline {
        if world.find_widget("Assembly Solver Warning").is_ok() {
            super::actions::conflict_choice(world, "accept");
            break;
        }
        if world.find_widget("Edit Constraint").is_err() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
}
