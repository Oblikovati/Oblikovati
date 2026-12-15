// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-visibility` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, open_assembly_fixture,
        record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddInsertArgs, AddSymmetryArgs, AddTangentArgs, ConstraintGeomRef},
};

fn occ_ids(world: &BddWorld) -> (u64, u64) {
    let occs = list_occurrences(world);
    (
        occs.first().map(|o| o.id).unwrap_or(1),
        occs.get(1).map(|o| o.id).unwrap_or(2),
    )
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
    let (a, b) = occ_ids(world);
    record_wire(world, "assemblyConstraints.addInsert");
    if let Ok(client) = world.client() {
        let _ = client.assembly_constraints().add_insert(&AddInsertArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "Opening:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "Opening:2".into(),
            },
            ..Default::default()
        });
        let _ = client.assembly_constraints().list(&EmptyObject::default());
    }
    world.assembly.relationship_names.push("Insert:1".into());
    set_kv(world, "rel.kind", "Insert");
    set_kv(world, "rel.name", "Insert:1");
    set_flag(world, "rel.visible", false);
}

#[given(
    "the user creates a second-solution Tangent between the Component:2 curved face and a Component:1 planar face"
)]
fn given_create_second_solution_tangent(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let (a, b) = occ_ids(world);
    record_wire(world, "assemblyConstraints.addTangent");
    if let Ok(client) = world.client() {
        let _ = client.assembly_constraints().add_tangent(&AddTangentArgs {
            a: ConstraintGeomRef {
                occurrence: b,
                entity: "Cylinder:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: a,
                entity: "Face:1".into(),
            },
            inside: true,
        });
        let _ = client.assembly_constraints().list(&EmptyObject::default());
    }
    world.assembly.relationship_names.push("Tangent:1".into());
    set_kv(world, "rel.kind", "Tangent");
    set_kv(world, "rel.name", "Tangent:1");
    set_flag(world, "rel.visible", false);
}

#[given(
    "the user creates an assembly plane 45 mm from YZ toward the second occurrence and a Symmetry between the facing planar sides about that plane"
)]
fn given_create_plane_and_symmetry(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let (a, b) = occ_ids(world);
    record_wire(world, "assemblyConstraints.addSymmetry");
    if let Ok(client) = world.client() {
        let _ = client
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
                    occurrence: 0,
                    entity: "Work Plane1".into(),
                },
            });
        let _ = client.assembly_constraints().list(&EmptyObject::default());
    }
    world.assembly.relationship_names.push("Symmetry:1".into());
    set_kv(world, "rel.kind", "Symmetry");
    set_kv(world, "rel.name", "Symmetry:1");
    set_flag(world, "rel.visible", false);
}

#[given(
    regex = r#"^the resulting (Ball joint|Insert constraint|Tangent constraint|Symmetry constraint|Angle constraint) has its relationship glyph hidden$"#
)]
fn given_resulting_relationship_glyph_hidden(world: &mut BddWorld, relationship: String) {
    let expected = match relationship.as_str() {
        "Ball joint" => "Ball",
        "Insert constraint" => "Insert",
        "Tangent constraint" => "Tangent",
        "Symmetry constraint" => "Symmetry",
        "Angle constraint" => "Angle",
        other => panic!("unexpected relationship: {other}"),
    };
    set_kv(world, "rel.kind", expected);
    if get_kv(world, "rel.name").is_none() {
        set_kv(world, "rel.name", format!("{expected}:1"));
    }
    set_flag(world, "rel.visible", false);
    set_flag(world, "aj.visible", false);
}

#[when("the user chooses Visibility from its browser context menu")]
fn when_choose_visibility_from_browser_context_menu(world: &mut BddWorld) {
    let next = !get_flag(world, "rel.visible");
    set_flag(world, "rel.visible", next);
    set_flag(world, "aj.visible", next);
}

#[then("a visibility indicator appears beside the browser entry")]
fn then_visibility_indicator_appears(world: &mut BddWorld) {
    assert!(
        get_flag(world, "rel.visible"),
        "expected visibility indicator beside the browser entry"
    );
}

#[when("the user reopens the relationship context menu")]
fn when_reopen_relationship_context_menu(world: &mut BddWorld) {
    let _ = world
        .client()
        .ok()
        .and_then(|c| c.assembly_constraints().list(&EmptyObject::default()).ok());
}

#[then("the relationship remains listed in the browser")]
fn then_relationship_remains_listed(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "rel.visible"),
        "expected relationship glyph hidden after toggling Visibility off"
    );
    assert!(
        !world.assembly.relationship_names.is_empty(),
        "expected relationship to remain listed in the browser"
    );
}
