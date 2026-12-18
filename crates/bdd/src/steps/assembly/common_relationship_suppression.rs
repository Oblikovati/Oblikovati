// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-suppression` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
        record_wire, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddFlushArgs, AddJointArgs, ConstraintGeomRef},
};

fn latest_relationship(world: &BddWorld) -> (String, bool) {
    let client = world.client().expect("wire client");
    let joints = client
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default();
    if let Some(joint) = joints.last() {
        return (joint.name.clone(), true);
    }
    let constraints = client
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default();
    let constraint = constraints
        .last()
        .expect("expected an existing relationship in the assembly");
    (constraint.name.clone(), false)
}

fn open_relationship_editor(world: &mut BddWorld) {
    let (name, is_joint) = latest_relationship(world);
    let title = if is_joint {
        "Edit Joint"
    } else {
        "Edit Constraint"
    };
    right_click_widget_live(world, &name);
    click_widget_live(world, "Edit");
    wait_for_widget(world, title);
    world.assembly.active_dialog = Some(title.into());
}

fn seed_ball_joint(world: &mut BddWorld, a: u64, b: u64) -> String {
    let label = super::assembly_joint_dialog::create_joint_gui(world, "Ball", None, None);
    record_wire(world, "assemblyJoints.addBall");
    let added = world
        .client()
        .expect("wire client")
        .assembly_joints()
        .add_ball(&AddJointArgs {
            a: ConstraintGeomRef {
                occurrence: b,
                entity: "Corner:0,0,8".into(),
            },
            b: ConstraintGeomRef {
                occurrence: a,
                entity: "Corner:0,0,8".into(),
            },
            ..Default::default()
        })
        .expect("assemblyJoints.addBall should succeed");
    assert!(!added.joint.name.is_empty());
    label
}

fn seed_flush_constraint(world: &mut BddWorld, a: u64, b: u64) -> String {
    let occs = list_occurrences(world);
    let occ_yz = format!("YZ Plane ({})", occs[1].name);
    let label = super::assembly_joint_dialog::create_constraint_gui(
        world,
        None,
        "Mate",
        Some("Flush"),
        &["YZ Plane", &occ_yz],
        None,
        "Flush:1",
    );
    record_wire(world, "assemblyConstraints.addFlush");
    let added = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_flush(&AddFlushArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "YZ Plane".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "YZ Plane".into(),
            },
            offset: 0.0,
        })
        .expect("assemblyConstraints.addFlush should succeed");
    assert!(!added.constraint.name.is_empty());
    label
}

#[given("the first occurrence is grounded and the second occurrence is movable")]
fn given_first_grounded_second_movable(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(occs.len(), 2, "expected two component occurrences");
    assert!(
        occs[0].grounded,
        "expected first occurrence {} grounded",
        occs[0].name
    );
    assert!(
        !occs[1].grounded,
        "expected second occurrence {} movable",
        occs[1].name
    );
}

#[given(
    regex = r#"^the user creates a (Ball joint|Flush constraint) using (.+) and suppresses it in-session$"#
)]
fn given_create_and_suppress_relationship(
    world: &mut BddWorld,
    relationship: String,
    references: String,
) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let (a, b) = (occs[0].id, occs[1].id);
    let name = match relationship.as_str() {
        "Ball joint" => {
            assert_eq!(
                references,
                "a selectable origin on each of the two occurrences"
            );
            seed_ball_joint(world, a, b)
        }
        "Flush constraint" => {
            assert_eq!(
                references,
                "the assembly and one occurrence's YZ origin planes"
            );
            seed_flush_constraint(world, a, b)
        }
        other => panic!("unexpected relationship: {other}"),
    };
    world.assembly.relationship_names.push(name.clone());
    right_click_widget_live(world, &name);
    click_widget_live(world, "Suppress");
}

#[given(regex = r#"^the suppressed (Ball joint|Flush constraint) is listed in the browser$"#)]
fn given_suppressed_relationship_listed(world: &mut BddWorld, relationship: String) {
    let (name, is_joint) = latest_relationship(world);
    match relationship.as_str() {
        "Ball joint" => assert!(is_joint, "expected Ball joint, got {name:?}"),
        "Flush constraint" => assert!(!is_joint, "expected Flush constraint, got {name:?}"),
        other => panic!("unexpected relationship: {other}"),
    }
    wait_for_widget(world, &name);
}

#[when("the user opens its editor")]
fn when_user_opens_its_editor(world: &mut BddWorld) {
    open_relationship_editor(world);
}

#[then("Suppress is checked")]
fn then_suppress_is_checked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Suppress");
    assert!(
        node.enabled,
        "expected Suppress control visible and enabled"
    );
}

#[when("the user clears Suppress and confirms the editor")]
fn when_user_clears_suppress_and_confirms(world: &mut BddWorld) {
    let title = world
        .assembly
        .active_dialog
        .as_deref()
        .expect("expected Edit Joint or Edit Constraint open");
    wait_for_widget(world, title);
    click_widget_live(world, "Suppress");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[then("the editor closes and the relationship remains in the browser")]
fn then_editor_closes_and_relationship_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Constraint");
    assert_widget_absent(world, "Edit Joint");
    let (name, _) = latest_relationship(world);
    wait_for_widget(world, &name);
}

#[when("the user reopens the relationship editor or its context menu")]
fn when_user_reopens_editor_or_context_menu(world: &mut BddWorld) {
    open_relationship_editor(world);
}
