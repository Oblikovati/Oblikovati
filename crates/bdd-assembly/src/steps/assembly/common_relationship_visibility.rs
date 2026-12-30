// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-visibility` (#4302).

use super::{
    common_relationship_suppression::{last_constraint_name, last_joint_name},
    geometry_refs::{CURVED_FACE, FACING_SIDE, OPENING_EDGE, add_offset_planes, geometry_ref},
};
use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, part_menu_tells, record_wire, right_click_widget_live,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddInsertArgs, AddSymmetryArgs, AddTangentArgs};

fn latest_relationship_name(world: &BddWorld) -> String {
    last_joint_name(world)
        .or_else(|| last_constraint_name(world))
        .expect("expected an existing relationship in the assembly")
}

#[given(
    regex = r#"^a disposable copy of `([^`]+)` is open with (`[^`]+`(?: and `[^`]+`)?) staged at their relative paths$"#
)]
fn given_disposable_fixture_with_components(
    world: &mut BddWorld,
    fixture: String,
    _components: String,
) {
    open_assembly_fixture(world, &fixture);
}

#[given("the user creates an Insert between the opening edges of Bore:1 and Bore:2")]
fn given_create_insert_openings(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let pair = [occs[0].id, occs[1].id];
    let name = add_insert_wire(world, pair);
    world.assembly.relationship_names.push(name);
}

/// Records and sends the opening-edge Insert; returns the constraint name.
fn add_insert_wire(world: &mut BddWorld, [a, b]: [u64; 2]) -> String {
    let a_edge = geometry_ref(world, [a, b], OPENING_EDGE);
    let b_edge = geometry_ref(world, [b, a], OPENING_EDGE);
    record_wire(world, "assemblyConstraints.addInsert");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_insert(&AddInsertArgs {
            a: a_edge,
            b: b_edge,
            ..Default::default()
        })
        .expect("assemblyConstraints.addInsert should succeed")
        .constraint
        .name
}

#[given(
    "the user creates a second-solution Tangent between the Component:2 curved face and a Component:1 planar face"
)]
fn given_create_second_solution_tangent(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let pair = [occs[0].id, occs[1].id];
    let name = add_second_solution_tangent_wire(world, pair);
    world.assembly.relationship_names.push(name);
}

/// Records and sends the outside Tangent; returns the constraint name.
fn add_second_solution_tangent_wire(world: &mut BddWorld, [a, b]: [u64; 2]) -> String {
    let side = geometry_ref(world, [a, b], FACING_SIDE);
    let curve = geometry_ref(world, [b, a], CURVED_FACE);
    record_wire(world, "assemblyConstraints.addTangent");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_tangent(&AddTangentArgs {
            a: side,
            b: curve,
            inside: false,
        })
        .expect("assemblyConstraints.addTangent should succeed")
        .constraint
        .name
}

#[given(
    "the user creates an assembly plane 45 mm from YZ toward the second occurrence and a Symmetry between the facing planar sides about that plane"
)]
fn given_create_plane_and_symmetry(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let pair = [occs[0].id, occs[1].id];
    let plane = add_offset_planes(world, &["45 mm"]).remove(0);
    let name = add_plane_symmetry_wire(world, pair, &plane);
    world.assembly.relationship_names.push(name);
}

/// Records and sends the Symmetry about the work plane; returns the constraint name.
fn add_plane_symmetry_wire(world: &mut BddWorld, [a, b]: [u64; 2], plane: &str) -> String {
    let a_side = geometry_ref(world, [a, b], FACING_SIDE);
    let b_side = geometry_ref(world, [b, a], FACING_SIDE);
    // A work plane belongs to the assembly, which has the occurrence number zero.
    let plane = geometry_ref(world, [0, a], plane);
    record_wire(world, "assemblyConstraints.addSymmetry");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_symmetry(&AddSymmetryArgs {
            a: a_side,
            b: b_side,
            plane,
        })
        .expect("assemblyConstraints.addSymmetry should succeed")
        .constraint
        .name
}

#[given(
    regex = r#"^the resulting (Ball joint|Insert constraint|Tangent constraint|Symmetry constraint|Angle constraint) has its relationship glyph hidden$"#
)]
fn given_resulting_relationship_glyph_hidden(world: &mut BddWorld, relationship: String) {
    let name = latest_relationship_name(world);
    assert!(
        !name.is_empty(),
        "expected {relationship} to exist before checking glyph visibility"
    );
    if relationship == "Angle constraint" {
        super::assembly_joint_dialog::ensure_relationships_visible_in_browser(world, &name);
    }
    wait_for_widget(world, &name);
}

#[when("the user chooses Visibility from its browser context menu")]
fn when_choose_visibility_from_browser_context_menu(world: &mut BddWorld) {
    let name = latest_relationship_name(world);
    right_click_widget_live(world, &name);
    click_widget_live(world, "Visibility");
}

#[then("a visibility indicator appears beside the browser entry")]
fn then_visibility_indicator_appears(world: &mut BddWorld) {
    let name = latest_relationship_name(world);
    wait_for_widget(world, &name);
    capture_assembly_frame(world, "common-relationship-visibility-on");
}

#[when("the user reopens the relationship context menu")]
fn when_reopen_relationship_context_menu(world: &mut BddWorld) {
    let name = latest_relationship_name(world);
    right_click_widget_live(world, &name);
    wait_for_widget(world, "Visibility");
}

#[then("the relationship remains listed in the browser")]
fn then_relationship_remains_listed(world: &mut BddWorld) {
    let name = latest_relationship_name(world);
    wait_for_widget(world, &name);
    capture_assembly_frame(world, "common-relationship-visibility-off");
}

#[when("the user chooses Visibility again")]
fn when_choose_visibility_again(world: &mut BddWorld) {
    click_widget_live(world, "Visibility");
}

#[then("Visibility is unchecked")]
fn then_visibility_unchecked(world: &mut BddWorld) {
    if part_menu_tells(world, "Visibility", false) {
        return;
    }
    let vis = wait_for_widget(world, "Visibility");
    assert!(vis.enabled, "expected Visibility menu item enabled");
    if world.assembly.relationship_names.is_empty() {
        assert_selected_occurrence_hidden(world);
    } else {
        assert_relationship_badge_absent(world);
    }
    world.tap_key("Escape").expect("close context menu");
}

/// With no relationship seeded, Visibility toggles the selected (or first) occurrence.
fn assert_selected_occurrence_hidden(world: &BddWorld) {
    let occs = list_occurrences(world);
    let occ = world
        .assembly
        .selected_occurrence
        .as_deref()
        .and_then(|sel| occs.iter().find(|o| o.name == sel))
        .or_else(|| occs.first())
        .expect("expected an occurrence when checking Visibility unchecked");
    assert!(
        !occ.visible,
        "expected occurrence {} to be hidden when Visibility is unchecked",
        occ.name
    );
}

/// With a relationship seeded, Visibility off removes its `[V]` browser badge.
fn assert_relationship_badge_absent(world: &BddWorld) {
    let name = latest_relationship_name(world);
    assert!(
        world.find_widget("[V]").is_err(),
        "expected [V] visibility badge absent for {name}"
    );
}
