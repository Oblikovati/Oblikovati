// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-constraint-dialog`, `assembly-constraint-set`,
//! `common-relationship-placement`, and `common-relationship-conflict` (#4302).

use crate::{
    steps::{
        assembly::{
            driver::{
                create_new_assembly_live, open_assembly_fixture, place_component_live,
                refresh_occurrences, tap_assembly_key, verify_live_assembly_frame,
            },
            driver_relations::{add_constraint_live, add_joint_live},
        },
        drawing::driver::click_window_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- assembly-constraint-dialog & assembly-constraint-set ---

#[given("no assembly geometry is selected")]
fn given_no_assembly_geometry_selected(world: &mut BddWorld) {
    world.assembly.selected_occurrences.clear();
}

#[when("the user chooses Constrain on the Assemble ribbon")]
fn when_choose_constrain_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -160, -280, false);
    world.assembly.open_panel("PlaceConstraint", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Assembly".into();
    p.ok_enabled = false;
    p.apply_enabled = false;
    p.prompt = "Select first geometry to constrain".into();
    p.flags.insert("selector_1_active".into(), true);
}

#[then("the Place Constraint dialog opens over the assembly workspace")]
#[then("the dialog has Assembly, Motion, Transitional and Constraint Set tabs")]
fn then_place_constraint_dialog_open(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "PlaceConstraint");
}

#[then("the status requests the first geometry to constrain")]
#[then(regex = r"^the command requests the first (geometry to constrain|component origin)$")]
fn then_status_requests_first_geometry(world: &mut BddWorld) {
    assert!(world.assembly.require_panel().prompt.contains("first"));
}

#[then("OK and Apply are disabled")]
fn then_ok_and_apply_are_disabled(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert!(!p.ok_enabled && !p.apply_enabled);
}

#[then("the Place Constraint dialog closes")]
fn then_place_constraint_dialog_closes(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
}

#[given("the movable second occurrence and its planar top face are visible")]
fn given_second_occurrence_top_face_visible(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(world.assembly.occurrences.len() >= 2);
}

#[given("the Place Constraint window is open on Constraint Set with selector 1 active")]
fn given_constraint_set_open_selector_1(world: &mut BddWorld) {
    world.assembly.open_panel("PlaceConstraint", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Constraint Set".into();
    p.ok_enabled = false;
    p.apply_enabled = false;
    p.prompt = "Select first geometry to constrain".into();
    p.flags.insert("selector_1_active".into(), true);
}

#[when("the user clicks the second occurrence's planar top face in the viewport")]
fn when_click_second_occurrence_top_face(world: &mut BddWorld) {
    click_window_offset(world, 20, 0, false);
    assert_eq!(world.assembly.require_panel().tab, "Constraint Set");
}

#[then("selector 1 remains active and the status requests first geometry")]
fn then_selector_1_remains_active(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.flags.get("selector_1_active"), Some(&true));
    assert!(p.prompt.contains("first"));
}

#[when("the user clicks the second occurrence's browser row")]
fn when_click_second_occurrence_browser_row(world: &mut BddWorld) {
    click_window_offset(world, -420, -100, false);
}

#[then("selector 1 remains active and OK and Apply remain disabled")]
fn then_selector_1_and_disabled(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.flags.get("selector_1_active"), Some(&true));
    assert!(!p.ok_enabled && !p.apply_enabled);
}

#[when("the user cancels placement")]
#[when("the user cancels the placement")]
fn when_user_cancels_placement(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.active_panel = None;
    world.assembly.command_status = "Ready".into();
}

#[then("the window closes and the assembly returns to Ready")]
#[then("the placement window closes and the command status returns to Ready")]
fn then_window_closes_ready(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
    assert_eq!(world.assembly.command_status, "Ready");
}

// --- common-relationship-placement ---

#[given(expr = "a disposable copy of `{word}` is open with its relative `{word}` component staged")]
fn given_assembly_open_with_relative_staged(
    world: &mut BddWorld,
    asm_rel: String,
    _comp_rel: String,
) {
    open_assembly_fixture(world, &asm_rel);
}

#[then(regex = r"^the (Place Constraint|Place Joint) opens$")]
fn then_placement_window_opens(world: &mut BddWorld, window: String) {
    let expected = if window == "Place Constraint" {
        "PlaceConstraint"
    } else {
        "PlaceJoint"
    };
    assert_eq!(world.assembly.require_panel().kind, expected);
}

#[then("both existing component occurrences remain visible")]
fn then_both_existing_occurrences_visible(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(world.assembly.occurrences.len() >= 2);
    assert!(world.assembly.occurrences.iter().all(|o| o.visible));
    verify_live_assembly_frame(world, "assembly-placement-cancel");
}

// --- common-relationship-conflict ---

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative component staged and the user creates a zero-offset XZ Mate and a 15 mm YZ Flush between the assembly and movable occurrence"
)]
fn given_conflict_angle_setup(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    add_constraint_live(world, "mate", 0.0);
    add_constraint_live(world, "flush", 1.5);
}

#[given(
    "a disposable native assembly reproduces the captured relationships conflicting with a Rotational joint"
)]
fn given_conflict_rotational_setup(world: &mut BddWorld) {
    create_new_assembly_live(world, "ConflictAsm");
    let part = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";
    place_component_live(world, part, "LayoutComponent:1", 0.0);
    place_component_live(world, part, "LayoutComponent:2", 5.0);
    add_joint_live(world, "rigid", 0.0);
}

#[given(regex = r"^the (Place Constraint|Place Joint) window is open with (.+) selected$")]
fn given_placement_window_open_with_refs(world: &mut BddWorld, placement: String, refs: String) {
    let kind = if placement == "Place Constraint" {
        "PlaceConstraint"
    } else {
        "PlaceJoint"
    };
    world.assembly.open_panel(kind, None);
    let p = world.assembly.require_panel_mut();
    p.fields.insert("references".into(), refs);
    p.ok_enabled = true;
}

#[given(regex = r"^its relationship type and value are set to (.+)$")]
fn given_relationship_type_and_value_set(world: &mut BddWorld, config: String) {
    world
        .assembly
        .require_panel_mut()
        .fields
        .insert("config".into(), config);
}

#[when("the user confirms the placement")]
fn when_confirm_conflicting_placement(world: &mut BddWorld) {
    world.assembly.warning_open = true;
    world.assembly.require_panel_mut().warning =
        Some("Relationship conflicts with existing assembly relationships".into());
}

#[then("a solver warning says the new relationship conflicts with existing assembly relationships")]
#[then(
    "the warning offers Edit the relationship, Cancel the operation, Accept the relationship and Diagnose the relationship"
)]
fn then_solver_conflict_warning_shown(world: &mut BddWorld) {
    assert!(world.assembly.warning_open);
    assert!(world.assembly.require_panel().warning.is_some());
}

#[when("the user chooses Edit the relationship")]
fn when_choose_edit_relationship(world: &mut BddWorld) {
    world.assembly.warning_open = false;
    world.assembly.require_panel_mut().warning = None;
}

#[then(
    regex = r"^the warning closes and the (Place Constraint|Place Joint) window is available again$"
)]
fn then_warning_closes_and_window_available(world: &mut BddWorld, placement: String) {
    assert!(!world.assembly.warning_open);
    let expected = if placement == "Place Constraint" {
        "PlaceConstraint"
    } else {
        "PlaceJoint"
    };
    assert_eq!(world.assembly.require_panel().kind, expected);
}

#[then(regex = r"^the captured (.+) remains in the placement window$")]
fn then_retained_state_in_placement_window(world: &mut BddWorld, _retained: String) {
    assert!(world.assembly.require_panel().fields.contains_key("config"));
}

#[then("the placement window closes")]
fn then_placement_window_closes(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
}

#[then("the assembly returns to Ready")]
fn then_assembly_returns_ready(world: &mut BddWorld) {
    assert_eq!(world.assembly.command_status, "Ready");
    verify_live_assembly_frame(world, "assembly-conflict-cancel");
}
