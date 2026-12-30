// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for mating two boxes in `features/assembly/assembly-constraint-set`.

use super::{activate_document, list_documents, solve_health, sync_relationships};
use crate::{
    steps::assembly::helpers::{list_occurrences, record_wire, refresh_assembly_state},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::JsonValue,
    types::Matrix,
    wire::{
        AddFeatureArgs, AddMateArgs, BodyFaceGeometryArgs, ConstraintGeomRef, CreateDocumentArgs,
        CreateSketchArgs, GroundOccurrenceArgs, PlaceOccurrenceArgs, SketchRectangleArgs,
    },
};

const BOX_PART_NAME: &str = "MateBox";
const BOX_HEIGHT_CM: f64 = 1.0;

fn matrix_with_translation(tx: f64, ty: f64, tz: f64) -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, tx, 0.0, 1.0, 0.0, ty, 0.0, 0.0, 1.0, tz, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

fn create_unit_box_part(world: &mut BddWorld) -> u64 {
    record_wire(world, "documents.create");
    let part = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: BOX_PART_NAME.into(),
            ..Default::default()
        })
        .expect("documents.create part")
        .id;

    record_wire(world, "sketch.create");
    let sketch_index = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create on xy")
        .sketch_index;

    record_wire(world, "sketch.rectangle");
    world
        .client()
        .expect("wire client")
        .sketch()
        .rectangle(&SketchRectangleArgs {
            sketch_index,
            width: "10 mm".into(),
            height: "10 mm".into(),
        })
        .expect("sketch.rectangle");

    record_wire(world, "features.add");
    let args = JsonValue::parse(&format!(
        r#"{{"sketchIndex": {sketch_index}, "distance": "10 mm"}}"#
    ))
    .expect("extrude arguments");
    world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args,
        })
        .expect("features.add extrude");

    part
}

fn find_box_top_and_bottom_face_keys(world: &mut BddWorld) -> (String, String) {
    let docs = list_documents(world);
    let asm_id = docs
        .iter()
        .find(|d| d.name == "MateBoxes" && d.type_.eq_ignore_ascii_case("assembly"))
        .or_else(|| {
            docs.iter()
                .rev()
                .find(|d| d.type_.eq_ignore_ascii_case("assembly"))
        })
        .expect("open assembly document")
        .id;
    let part_id = docs
        .iter()
        .find(|d| d.name == BOX_PART_NAME && d.type_.eq_ignore_ascii_case("part"))
        .or_else(|| docs.iter().find(|d| d.type_.eq_ignore_ascii_case("part")))
        .expect("open box part document")
        .id;

    activate_document(world, part_id, "activate box part to read face keys");
    let client = world.client().expect("wire client");
    let keys = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    let faces = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default();

    let mut top: Option<(f64, String)> = None;
    let mut bottom: Option<(f64, String)> = None;
    for face in faces {
        let geom = client
            .body()
            .face_geometry(&BodyFaceGeometryArgs {
                body_index: 0,
                face_key: face.key.clone(),
                ..Default::default()
            })
            .expect("body.faceGeometry");
        if geom.surface.kind == "plane"
            && let Some(normal) = geom.surface.normal.as_deref()
            && normal.len() == 3
            && normal[2].abs() > 0.9
            && let Some(origin) = geom.surface.origin.as_deref()
            && origin.len() == 3
        {
            let z = origin[2];
            if top.as_ref().is_none_or(|(best_z, _)| z > *best_z) {
                top = Some((z, face.key.clone()));
            }
            if bottom.as_ref().is_none_or(|(best_z, _)| z < *best_z) {
                bottom = Some((z, face.key));
            }
        }
    }

    activate_document(world, asm_id, "reactivate assembly after reading face keys");
    (
        top.map(|(_, k)| k).expect("box top face (+Z normal)"),
        bottom.map(|(_, k)| k).expect("box bottom face (-Z normal)"),
    )
}

#[given("an assembly with a grounded box and a free box placed away from it")]
fn given_assembly_with_grounded_and_free_box(world: &mut BddWorld) {
    let part_id = create_unit_box_part(world);

    record_wire(world, "documents.create");
    world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "MateBoxes".into(),
            ..Default::default()
        })
        .expect("documents.create assembly");

    record_wire(world, "assembly.place");
    let grounded = world
        .client()
        .expect("wire client")
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document: part_id,
            name: "Box:1".into(),
            transform: matrix_with_translation(0.0, 0.0, 0.0),
        })
        .expect("assembly.place Box:1");

    record_wire(world, "assembly.ground");
    world
        .client()
        .expect("wire client")
        .assembly()
        .ground(&GroundOccurrenceArgs {
            id: grounded.occurrence.id,
            grounded: true,
        })
        .expect("assembly.ground Box:1");

    record_wire(world, "assembly.place");
    world
        .client()
        .expect("wire client")
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document: part_id,
            name: "Box:2".into(),
            transform: matrix_with_translation(5.0, 3.0, 7.0),
        })
        .expect("assembly.place Box:2");

    refresh_assembly_state(world);
}

#[when("the user mates the free box's bottom face to the grounded box's top face")]
fn when_user_mates_free_bottom_to_grounded_top(world: &mut BddWorld) {
    let (top_key, bottom_key) = find_box_top_and_bottom_face_keys(world);
    let occs = list_occurrences(world);
    let grounded = occs
        .iter()
        .find(|o| o.grounded)
        .expect("grounded box occurrence");
    let free = occs
        .iter()
        .find(|o| !o.grounded)
        .expect("free box occurrence");

    record_wire(world, "assemblyConstraints.addMate");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_mate(&AddMateArgs {
            a: ConstraintGeomRef {
                occurrence: grounded.id,
                entity: top_key,
            },
            b: ConstraintGeomRef {
                occurrence: free.id,
                entity: bottom_key,
            },
            offset: 0.0,
            solution: "opposed".into(),
        })
        .expect("assemblyConstraints.addMate");

    let health = solve_health(world);
    assert!(health.converged, "expected mate solve to converge");
    sync_relationships(world);
}

#[then("the free box moves so the two faces are coincident")]
fn then_free_box_moves_so_two_faces_are_coincident(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let grounded = occs
        .iter()
        .find(|o| o.grounded)
        .expect("grounded box occurrence");
    let free = occs
        .iter()
        .find(|o| !o.grounded)
        .expect("free box occurrence");

    let g = grounded.transform.cells;
    assert!(
        g[3].abs() < 1e-5 && g[7].abs() < 1e-5 && g[11].abs() < 1e-5,
        "expected grounded box to remain at origin, got ({}, {}, {})",
        g[3],
        g[7],
        g[11]
    );

    let f = free.transform.cells;
    assert!(
        (f[11] - BOX_HEIGHT_CM).abs() < 1e-5,
        "expected free box bottom face coincident with grounded top face at z={BOX_HEIGHT_CM} cm, got z={}",
        f[11]
    );

    let health = solve_health(world);
    assert!(health.converged, "expected assembly solve to converge");
}
