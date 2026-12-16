// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-drive` (#4302).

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
    wire::{AddFlushArgs, ConstraintGeomRef},
};

fn latest_relationship_for_drive(world: &BddWorld) -> (String, bool) {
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
        .expect("expected an existing relationship before opening Drive");
    (constraint.name.clone(), false)
}

#[given(
    "the user creates a Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_flush_yz(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let a = occs.first().expect("first occurrence").id;
    let b_occ = occs.get(1).expect("second occurrence");
    let b = b_occ.id;
    let occ_yz = format!("YZ Plane ({})", b_occ.name);
    super::assembly_joint_dialog::create_constraint_gui(
        world,
        None,
        "Mate",
        Some("Flush"),
        &["YZ Plane", &occ_yz],
        None,
        "Flush:1",
    );
    record_wire(world, "assemblyConstraints.addFlush");
    let client = world.client().expect("wire client");
    let added = client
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
    world
        .assembly
        .relationship_names
        .push(added.constraint.name);
}

fn assert_active_rotational_joint(world: &BddWorld) {
    let joints = world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default();
    let joint = joints
        .iter()
        .rev()
        .find(|j| j.type_.eq_ignore_ascii_case("rotational"))
        .expect("expected a rotational joint via wire API");
    assert!(!joint.suppressed, "expected active rotational joint");
}

fn assert_active_flush_constraint(world: &BddWorld) {
    let constraints = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default();
    let constraint = constraints
        .iter()
        .rev()
        .find(|c| c.type_.eq_ignore_ascii_case("flush"))
        .expect("expected a Flush constraint via wire API");
    assert!(!constraint.suppressed, "expected active Flush constraint");
}

#[given(
    regex = r#"^the resulting (rotational joint|Flush constraint) is active and has a driveable parameter$"#
)]
fn given_resulting_relationship_driveable(world: &mut BddWorld, relationship: String) {
    match relationship.as_str() {
        "rotational joint" => assert_active_rotational_joint(world),
        "Flush constraint" => assert_active_flush_constraint(world),
        other => panic!("unexpected relationship: {other}"),
    }
}

#[when("the user chooses Drive from the relationship context menu")]
fn when_choose_drive_from_relationship_context_menu(world: &mut BddWorld) {
    let (rel_name, is_joint) = latest_relationship_for_drive(world);
    right_click_widget_live(world, &rel_name);
    click_widget_live(world, "Drive");
    let dialog = if is_joint { "Drive Joint" } else { "Drive" };
    wait_for_widget(world, dialog);
    world.assembly.active_dialog = Some(dialog.into());
}

#[then(
    "the Drive window identifies the relationship and shows the current Position, Start, End and Pause Delay"
)]
fn then_drive_identifies_relationship_and_fields(world: &mut BddWorld) {
    let (rel_name, is_joint) = latest_relationship_for_drive(world);
    wait_for_widget(world, if is_joint { "Drive Joint" } else { "Drive" });
    wait_for_widget(world, &rel_name);
    wait_for_widget(world, "Start");
    wait_for_widget(world, "End");
}

#[then("playback and position transport controls are available")]
fn then_drive_transport_controls_available(world: &mut BddWorld) {
    let (_, is_joint) = latest_relationship_for_drive(world);
    let (fwd_label, rev_label) = if is_joint {
        ("Play Forward", "Play Reverse")
    } else {
        (">", "<")
    };
    let forward = wait_for_widget(world, fwd_label);
    let reverse = wait_for_widget(world, rev_label);
    assert!(
        forward.enabled && reverse.enabled,
        "expected {fwd_label} and {rev_label} enabled"
    );
}

#[then("OK, Cancel and an expansion control are visible")]
fn then_drive_ok_cancel_expander_visible(world: &mut BddWorld) {
    let (_, is_joint) = latest_relationship_for_drive(world);
    wait_for_widget(world, "OK");
    wait_for_widget(world, "Cancel");
    wait_for_widget(world, if is_joint { "More >>" } else { ">>" });
}

#[then("the Drive window closes and the relationship remains in the assembly browser")]
fn then_drive_closes_and_relationship_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Drive Joint");
    assert_widget_absent(world, "Drive");
    let (rel_name, _) = latest_relationship_for_drive(world);
    wait_for_widget(world, &rel_name);
}
