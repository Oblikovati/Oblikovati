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

/// Name of the newest assembly joint over the wire; shared by the common-relationship steps.
pub(super) fn last_joint_name(world: &BddWorld) -> Option<String> {
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default()
        .last()
        .map(|joint| joint.name.clone())
}

/// Name of the newest assembly constraint over the wire; shared by the common-relationship steps.
pub(super) fn last_constraint_name(world: &BddWorld) -> Option<String> {
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default()
        .last()
        .map(|constraint| constraint.name.clone())
}

/// Newest relationship as `(name, is_joint)`, joints first; panics with `missing` when none exists.
pub(super) fn latest_relationship_or_panic(world: &BddWorld, missing: &str) -> (String, bool) {
    if let Some(name) = last_joint_name(world) {
        return (name, true);
    }
    (last_constraint_name(world).expect(missing), false)
}

fn latest_relationship(world: &BddWorld) -> (String, bool) {
    latest_relationship_or_panic(world, "expected an existing relationship in the assembly")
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

/// Places an assembly-to-occurrence origin-plane Mate solution through the GUI and returns its label.
pub(super) fn create_origin_plane_mate_gui(
    world: &mut BddWorld,
    solution: &str,
    plane: &str,
    occurrence_name: &str,
    value_field: Option<(&str, &str)>,
    expected_prefix: &str,
) -> String {
    let occ_plane = format!("{plane} ({occurrence_name})");
    super::assembly_joint_dialog::create_constraint_gui(
        world,
        None,
        "Mate",
        Some(solution),
        &[plane, &occ_plane],
        value_field,
        expected_prefix,
    )
}

/// Records and sends the wire twin of a zero-offset YZ-plane Flush and returns the constraint name.
fn add_yz_flush_wire(world: &mut BddWorld, a: u64, b: u64) -> String {
    record_wire(world, "assemblyConstraints.addFlush");
    let yz_ref = |occurrence| ConstraintGeomRef {
        occurrence,
        entity: "YZ Plane".into(),
    };
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_flush(&AddFlushArgs {
            a: yz_ref(a),
            b: yz_ref(b),
            offset: 0.0,
        })
        .expect("assemblyConstraints.addFlush should succeed")
        .constraint
        .name
}

/// Creates the YZ Flush in the GUI and over the wire; returns `(gui label, wire constraint name)`.
pub(super) fn create_yz_flush(
    world: &mut BddWorld,
    a: u64,
    b: u64,
    occurrence_name: &str,
) -> (String, String) {
    let label =
        create_origin_plane_mate_gui(world, "Flush", "YZ Plane", occurrence_name, None, "Flush:1");
    (label, add_yz_flush_wire(world, a, b))
}

fn seed_flush_constraint(world: &mut BddWorld, a: u64, b: u64) -> String {
    let occs = list_occurrences(world);
    let (label, name) = create_yz_flush(world, a, b, &occs[1].name);
    assert!(!name.is_empty());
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

/// Seeds the Ball joint or Flush constraint the scenario names after checking its reference wording.
fn seed_named_relationship(
    world: &mut BddWorld,
    relationship: &str,
    references: &str,
    a: u64,
    b: u64,
) -> String {
    match relationship {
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
    }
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
    let name = seed_named_relationship(world, &relationship, &references, a, b);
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
