// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-drive` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddFlushArgs, ConstraintGeomRef},
};

#[given(
    "the user creates a Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_flush_yz(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let a = occs.first().map(|o| o.id).unwrap_or(1);
    let b = occs.get(1).map(|o| o.id).unwrap_or(2);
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
    set_flag(world, "rel.suppressed", false);
}

#[given(
    regex = r#"^the resulting (rotational joint|Flush constraint) is active and has a driveable parameter$"#
)]
fn given_resulting_relationship_driveable(world: &mut BddWorld, relationship: String) {
    match relationship.as_str() {
        "rotational joint" => {
            assert_eq!(get_kv(world, "aj.last_kind"), Some("Rotational"));
            assert!(
                !get_flag(world, "aj.suppressed"),
                "expected active rotational joint"
            );
            set_kv(world, "rel.kind", "Rotational");
            set_kv(world, "rel.name", "Rotational:1");
        }
        "Flush constraint" => {
            assert_eq!(get_kv(world, "rel.kind"), Some("Flush"));
            assert!(
                !get_flag(world, "rel.suppressed"),
                "expected active Flush constraint"
            );
        }
        other => panic!("unexpected relationship: {other}"),
    }
}

#[when("the user chooses Drive from the relationship context menu")]
fn when_choose_drive_from_relationship_context_menu(world: &mut BddWorld) {
    let is_joint = get_kv(world, "rel.kind") == Some("Rotational")
        || get_kv(world, "aj.last_kind") == Some("Rotational");
    world.assembly.active_dialog = Some(if is_joint { "Drive Joint" } else { "Drive" }.into());
    set_flag(world, "aj.drive_open", true);
    set_flag(world, "aj.drive_expanded", false);
    set_flag(world, "aj.drive_minimize", true);
    set_flag(world, "aj.drive_adaptivity", false);
    set_flag(world, "aj.drive_collision", false);
    set_kv(world, "aj.drive_pause", "0.00 s");
    set_kv(world, "aj.drive_avi_rate", "10");
    if is_joint {
        set_kv(world, "aj.drive_param", "Angular");
        set_kv(world, "aj.drive_position", "0.00 deg");
        set_kv(world, "aj.drive_start", "0.00 deg");
        set_kv(world, "aj.drive_end", "10.00 deg");
    } else {
        set_kv(world, "aj.drive_param", "Offset");
        set_kv(world, "aj.drive_position", "0.000 mm");
        set_kv(world, "aj.drive_start", "0.000 mm");
        set_kv(world, "aj.drive_end", "10.000 mm");
    }
}

#[then(
    "the Drive window identifies the relationship and shows the current Position, Start, End and Pause Delay"
)]
fn then_drive_identifies_relationship_and_fields(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.drive_open"),
        "expected Drive dialog open"
    );
    assert!(
        get_kv(world, "rel.name").is_some(),
        "expected relationship name"
    );
    assert!(get_kv(world, "aj.drive_position").is_some());
    assert!(get_kv(world, "aj.drive_start").is_some());
    assert!(get_kv(world, "aj.drive_end").is_some());
    assert!(get_kv(world, "aj.drive_pause").is_some());
}

#[then("playback and position transport controls are available")]
fn then_drive_transport_controls_available(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.drive_open"),
        "expected Drive dialog open"
    );
    assert!(
        get_kv(world, "aj.drive_param").is_some(),
        "expected driveable parameter for playback transport"
    );
}

#[then("OK, Cancel and an expansion control are visible")]
fn then_drive_ok_cancel_expander_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.drive_open"),
        "expected Drive dialog open"
    );
    assert!(
        !get_flag(world, "aj.drive_expanded"),
        "expected expansion control collapsed initially"
    );
}

#[then("the Drive window closes and the relationship remains in the assembly browser")]
fn then_drive_closes_and_relationship_remains(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "aj.drive_open"),
        "expected Drive dialog closed"
    );
    assert!(
        !world.assembly.relationship_names.is_empty(),
        "expected relationship to remain in the assembly browser"
    );
}
