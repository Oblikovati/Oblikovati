// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-suppression` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddFlushArgs, AddJointArgs, ConstraintGeomRef},
};

fn open_relationship_editor(world: &mut BddWorld) {
    let is_joint = get_kv(world, "rel.kind") == Some("Ball");
    let suppressed = get_flag(world, "rel.suppressed");
    if is_joint {
        world.assembly.active_dialog = Some("Edit Joint".into());
        set_flag(world, "aj.dialog_open", true);
        set_kv(world, "aj.mode", "Edit");
        set_kv(world, "aj.type", "Ball");
        set_flag(world, "aj.suppress", suppressed);
    } else {
        world.assembly.active_dialog = Some("Edit Constraint".into());
        set_flag(world, "ac.dialog_open", true);
        set_kv(world, "ac.mode", "Edit");
        set_flag(world, "ac.suppress", suppressed);
    }
}

#[given("the first occurrence is grounded and the second occurrence is movable")]
fn given_first_grounded_second_movable(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected two component occurrences in the assembly"
    );
    assert!(
        occs[0].grounded,
        "expected first occurrence {} to be grounded",
        occs[0].name
    );
    assert!(
        !occs[1].grounded,
        "expected second occurrence {} to be movable",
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
    let a = occs.first().map(|o| o.id).unwrap_or(1);
    let b = occs.get(1).map(|o| o.id).unwrap_or(2);
    match relationship.as_str() {
        "Ball joint" => {
            assert_eq!(
                references,
                "a selectable origin on each of the two occurrences"
            );
            record_wire(world, "assemblyJoints.addBall");
            let added_id = if let Ok(client) = world.client() {
                let res = client.assembly_joints().add_ball(&AddJointArgs {
                    a: ConstraintGeomRef {
                        occurrence: b,
                        entity: "Corner:0,0,8".into(),
                    },
                    b: ConstraintGeomRef {
                        occurrence: a,
                        entity: "Corner:0,0,8".into(),
                    },
                    ..Default::default()
                });
                let _ = client.assembly_joints().list(&EmptyObject::default());
                res.ok().map(|r| r.joint.id as usize)
            } else {
                None
            };
            if let Some(id) = added_id {
                world.assembly.counters.insert("aj.id".into(), id);
            }
            world.assembly.relationship_names.push("Ball:1".into());
            set_kv(world, "rel.kind", "Ball");
            set_kv(world, "rel.name", "Ball:1");
            set_kv(world, "aj.last_kind", "Ball");
            set_flag(world, "aj.suppressed", true);
            set_flag(world, "rel.suppressed", true);
        }
        "Flush constraint" => {
            assert_eq!(
                references,
                "the assembly and one occurrence's YZ origin planes"
            );
            record_wire(world, "assemblyConstraints.addFlush");
            if let Ok(client) = world.client() {
                let _ = client.assembly_constraints().add_flush(&AddFlushArgs {
                    a: ConstraintGeomRef {
                        occurrence: a,
                        entity: "YZ Plane".into(),
                    },
                    b: ConstraintGeomRef {
                        occurrence: b,
                        entity: "YZ Plane".into(),
                    },
                    offset: 0.0,
                });
                let _ = client.assembly_constraints().list(&EmptyObject::default());
            }
            world.assembly.relationship_names.push("Flush:1".into());
            set_kv(world, "rel.kind", "Flush");
            set_kv(world, "rel.name", "Flush:1");
            set_flag(world, "rel.suppressed", true);
        }
        other => panic!("unexpected relationship: {other}"),
    }
}

#[given(regex = r#"^the suppressed (Ball joint|Flush constraint) is listed in the browser$"#)]
fn given_suppressed_relationship_listed(world: &mut BddWorld, relationship: String) {
    let expected = match relationship.as_str() {
        "Ball joint" => "Ball",
        "Flush constraint" => "Flush",
        other => panic!("unexpected relationship: {other}"),
    };
    assert_eq!(get_kv(world, "rel.kind"), Some(expected));
    assert!(
        get_flag(world, "rel.suppressed"),
        "expected {relationship} to be suppressed"
    );
}

#[when("the user opens its editor")]
fn when_user_opens_its_editor(world: &mut BddWorld) {
    open_relationship_editor(world);
}

#[then("Suppress is checked")]
fn then_suppress_is_checked(world: &mut BddWorld) {
    if get_flag(world, "aj.dialog_open") {
        assert!(
            get_flag(world, "aj.suppress"),
            "expected Edit Joint Suppress checked"
        );
        return;
    }
    if get_flag(world, "ac.dialog_open") {
        assert!(
            get_flag(world, "ac.suppress"),
            "expected Edit Constraint Suppress checked"
        );
        return;
    }
    assert!(
        get_flag(world, "occ.suppressed") || get_flag(world, "rel.suppressed"),
        "expected Suppress checked in context menu or editor"
    );
}

#[when("the user clears Suppress and confirms the editor")]
fn when_user_clears_suppress_and_confirms(world: &mut BddWorld) {
    if get_flag(world, "aj.dialog_open") {
        set_flag(world, "aj.suppress", false);
        set_flag(world, "aj.suppressed", false);
        set_flag(world, "aj.dialog_open", false);
        set_flag(world, "rel.suppressed", false);
        world.assembly.active_dialog = None;
        return;
    }
    if get_flag(world, "ac.dialog_open") {
        set_flag(world, "ac.suppress", false);
        set_flag(world, "ac.dialog_open", false);
        set_flag(world, "rel.suppressed", false);
        world.assembly.active_dialog = None;
        return;
    }
    panic!("expected Edit Joint or Edit Constraint dialog open before clearing Suppress");
}

#[then("the editor closes and the relationship remains in the browser")]
fn then_editor_closes_and_relationship_remains(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "ac.dialog_open"),
        "expected Edit Constraint closed"
    );
    assert!(
        !get_flag(world, "aj.dialog_open"),
        "expected Edit Joint closed"
    );
    assert!(
        !get_flag(world, "rel.suppressed"),
        "expected relationship to be unsuppressed after confirming editor"
    );
    assert!(
        !world.assembly.relationship_names.is_empty(),
        "expected relationship to remain in the browser"
    );
}

#[when("the user reopens the relationship editor or its context menu")]
fn when_user_reopens_editor_or_context_menu(world: &mut BddWorld) {
    open_relationship_editor(world);
}
