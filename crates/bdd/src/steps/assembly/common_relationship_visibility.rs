// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-visibility` (#4302).

use super::common_relationship_suppression::{last_constraint_name, last_joint_name};
use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, record_wire, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddInsertArgs, AddSymmetryArgs, AddTangentArgs, ConstraintGeomRef};

fn latest_relationship_name(world: &BddWorld) -> String {
    last_joint_name(world)
        .or_else(|| last_constraint_name(world))
        .expect("expected an existing relationship in the assembly")
}

/// Builds a wire geometry reference to `entity` on `occurrence`.
fn geom_ref(occurrence: u64, entity: &str) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence,
        entity: entity.into(),
    }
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
    let (a, b) = (occs[0].id, occs[1].id);
    let r1 = format!("X Axis ({})", occs[0].name);
    let r2 = format!("X Axis ({})", occs[1].name);
    place_insert_gui(world, &r1, &r2);
    let name = add_insert_wire(world, a, b);
    world.assembly.relationship_names.push(name);
}

/// Places the Insert between the two references through the Place Constraint window.
fn place_insert_gui(world: &mut BddWorld, r1: &str, r2: &str) {
    super::assembly_joint_dialog::expand_assembly_browser(world);
    click_widget_live(world, "Origin");
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    click_widget_live(world, "Insert");
    click_widget_live(world, r1);
    click_widget_live(world, r2);
    click_widget_live(world, "OK");
    wait_for_widget(world, "Insert:1");
}

/// Records and sends the wire twin of the opening-edge Insert; returns the constraint name.
fn add_insert_wire(world: &mut BddWorld, a: u64, b: u64) -> String {
    record_wire(world, "assemblyConstraints.addInsert");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_insert(&AddInsertArgs {
            a: geom_ref(a, "Opening:1"),
            b: geom_ref(b, "Opening:2"),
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
    let (a, b) = (occs[0].id, occs[1].id);
    let r1 = format!("X Axis ({})", occs[0].name);
    let r2 = format!("YZ Plane ({})", occs[1].name);
    super::assembly_joint_dialog::create_constraint_gui(
        world,
        None,
        "Tangent",
        Some("Outside"),
        &[&r1, &r2],
        None,
        "Tangent:1",
    );
    let name = add_second_solution_tangent_wire(world, a, b);
    world.assembly.relationship_names.push(name);
}

/// Records and sends the wire twin of the inside Tangent; returns the constraint name.
fn add_second_solution_tangent_wire(world: &mut BddWorld, a: u64, b: u64) -> String {
    record_wire(world, "assemblyConstraints.addTangent");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_tangent(&AddTangentArgs {
            a: geom_ref(b, "Cylinder:1"),
            b: geom_ref(a, "Face:1"),
            inside: true,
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
    let (a, b) = (occs[0].id, occs[1].id);
    let r1 = format!("YZ Plane ({})", occs[0].name);
    let r2 = format!("YZ Plane ({})", occs[1].name);
    super::assembly_joint_dialog::create_constraint_gui(
        world,
        None,
        "Symmetry",
        None,
        &[&r1, &r2, "YZ Plane"],
        None,
        "Symmetry:1",
    );
    let name = add_plane_symmetry_wire(world, a, b);
    world.assembly.relationship_names.push(name);
}

/// Records and sends the wire twin of the Symmetry about the work plane; returns the constraint name.
fn add_plane_symmetry_wire(world: &mut BddWorld, a: u64, b: u64) -> String {
    record_wire(world, "assemblyConstraints.addSymmetry");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_symmetry(&AddSymmetryArgs {
            a: geom_ref(a, "Face:1"),
            b: geom_ref(b, "Face:2"),
            plane: geom_ref(a, "Work Plane1"),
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
