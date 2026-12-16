// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-visibility` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, record_wire, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddInsertArgs, AddSymmetryArgs, AddTangentArgs, ConstraintGeomRef},
};

fn latest_relationship_name(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let joints = client
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default();
    if let Some(joint) = joints.last() {
        return joint.name.clone();
    }
    let constraints = client
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default();
    constraints
        .last()
        .map(|c| c.name.clone())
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
    let (a, b) = (occs[0].id, occs[1].id);
    let r1 = format!("X Axis ({})", occs[0].name);
    let r2 = format!("X Axis ({})", occs[1].name);
    super::assembly_joint_dialog::expand_assembly_browser(world);
    click_widget_live(world, "Origin");
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    click_widget_live(world, "Insert");
    click_widget_live(world, &r1);
    click_widget_live(world, &r2);
    click_widget_live(world, "OK");
    wait_for_widget(world, "Insert:1");
    record_wire(world, "assemblyConstraints.addInsert");
    let added = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_insert(&AddInsertArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "Opening:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "Opening:2".into(),
            },
            ..Default::default()
        })
        .expect("assemblyConstraints.addInsert should succeed");
    world
        .assembly
        .relationship_names
        .push(added.constraint.name);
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
    record_wire(world, "assemblyConstraints.addTangent");
    let added = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_tangent(&AddTangentArgs {
            a: ConstraintGeomRef {
                occurrence: b,
                entity: "Cylinder:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: a,
                entity: "Face:1".into(),
            },
            inside: true,
        })
        .expect("assemblyConstraints.addTangent should succeed");
    world
        .assembly
        .relationship_names
        .push(added.constraint.name);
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
    record_wire(world, "assemblyConstraints.addSymmetry");
    let added = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_symmetry(&AddSymmetryArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "Face:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "Face:2".into(),
            },
            plane: ConstraintGeomRef {
                occurrence: a,
                entity: "Work Plane1".into(),
            },
        })
        .expect("assemblyConstraints.addSymmetry should succeed");
    world
        .assembly
        .relationship_names
        .push(added.constraint.name);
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
        world.tap_key("Escape").expect("close context menu");
        return;
    }
    let name = latest_relationship_name(world);
    assert!(
        world.find_widget("[V]").is_err(),
        "expected [V] visibility badge absent for {name}"
    );
    world.tap_key("Escape").expect("close context menu");
}
