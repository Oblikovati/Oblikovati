// SPDX-License-Identifier: GPL-2.0-only
//! The solid, assembly, and drawing commands use a surface of the surface tools (#4405).

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        domain_checks::save_close_and_reopen_active_part,
        geometry_probe::{Point3, distance, edge_key, edge_samples, face_key, feature_body},
        shared::{add_named_feature, list_model_features},
        surfaces_ext::faces::volume_of,
    },
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::Matrix,
    wire::{
        ActivateDocumentArgs, AddBaseViewArgs, AddFlushArgs, ConstraintGeomRef, CreateDocumentArgs,
        FeatureInfo, MeasureArgs, PlaceOccurrenceArgs, SaveDocumentAsArgs, SetModelReferenceArgs,
    },
};
use serde_json::json;

const SURFACE: &str = "ClassASrf1";
/// Side of the square that the trim leaves, and thickness of its plate, in cm.
const SIDE: f64 = 5.0;
const THICKNESS: f64 = 1.0;
const RADIUS: f64 = 0.2;
const SAME_CM3: f64 = 1e-3; // tol:display
const SAME_CM: f64 = 1e-4; // tol:display
/// Distance in cm between the two components before the constraint.
const APART: f64 = 3.0;

#[when(
    "I trim, thicken, fillet, mirror, pattern, combine, measure, constrain in an assembly and place 2D drawing views of it"
)]
fn when_run_downstream_commands(world: &mut BddWorld) {
    trim_to_quarter(world);
    thicken_and_round(world);
    copy_and_join(world);
    measure_plate(world);
    let part = save_part(world);
    constrain_in_assembly(world, part);
    draw_view(world);
    activate(world, part);
}

/// The plane surface goes from 0 to 10 cm along X and Y.
fn trim_to_quarter(world: &mut BddWorld) {
    let mut target = SURFACE;
    for (name, normal) in [("Trim1", [-1.0, 0.0, 0.0]), ("Trim2", [0.0, -1.0, 0.0])] {
        let args = json!({
            "targetFaceKey": face_key(world, target),
            "origin": [SIDE, SIDE, 0.0], "normal": normal, "keepPositive": true
        });
        add_named_feature(world, "trim", args, name);
        target = name;
    }
}

/// Volume in cm³ of one plate with its round edge.
fn plate_volume() -> f64 {
    let corner = (1.0 - std::f64::consts::FRAC_PI_4) * RADIUS * RADIUS;
    (SIDE * SIDE - corner) * THICKNESS
}

fn assert_volume(world: &BddWorld, after: &str, wanted: f64) {
    let bodies = live_bodies(world);
    let solids = bodies.iter().filter(|body| body.feature_name != "Trim2");
    let volume: f64 = solids.map(|body| volume_of(world, body)).sum();
    assert!(
        (volume - wanted).abs() <= SAME_CM3,
        "after {after}: expected {wanted} cm³, got {volume} from {bodies:?}"
    );
}

fn edge_at(world: &BddWorld, name: &str, near: Point3) -> String {
    let count = feature_body(world, name)
        .edge_keys
        .map_or(0, |keys| keys.len());
    let is_there =
        |index: &usize| distance(edge_samples(world, name, *index, 3)[1], near) <= SAME_CM;
    let index = (0..count).find(is_there);
    let index = index.unwrap_or_else(|| panic!("{name}: no edge with its middle at {near:?} cm"));
    edge_key(world, name, index)
}

fn thicken_and_round(world: &mut BddWorld) {
    let args = json!({
        "thickness": format!("{THICKNESS} cm"), "direction": "positive", "operation": "newSolid",
        "faceRefs": [face_key(world, "Trim2")]
    });
    add_named_feature(world, "thicken", args, "Thicken1");
    assert_volume(world, "Thicken", SIDE * SIDE * THICKNESS);
    let corner = edge_at(world, "Thicken1", [SIDE, SIDE, THICKNESS / 2.0]);
    let args = json!({ "edgeRefs": [corner], "radius": format!("{RADIUS} cm") });
    add_named_feature(world, "fillet", args, "Fillet1");
    assert_volume(world, "Fillet", plate_volume());
}

/// Each copy touches the first plate, because a pattern and Combine make one solid.
fn copy_and_join(world: &mut BddWorld) {
    let args = json!({
        "sourceFeatures": ["Thicken1", "Fillet1"], "mode": "body",
        "origin": [0.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0]
    });
    add_named_feature(world, "mirror", args, "Mirror1");
    assert_volume(world, "Mirror", 2.0 * plate_volume());
    let args = json!({
        "sourceFeatures": ["Thicken1"], "countX": 2, "stepX": [SIDE, 0.0, 0.0]
    });
    add_named_feature(world, "patternRectangular", args, "Pattern1");
    assert_volume(world, "Pattern", 3.0 * plate_volume());
    join_bodies(world);
    assert_volume(world, "Combine", 3.0 * plate_volume());
}

fn join_bodies(world: &mut BddWorld) {
    let before = live_bodies(world);
    let index = |name: &str| {
        // Combine counts only the solid bodies.
        let mut solids = before.iter().filter(|body| body.solid);
        let index = solids.position(|body| body.feature_name == name);
        index.unwrap_or_else(|| panic!("{name}: no solid body in {before:?}"))
    };
    let args = json!({
        "targetIndex": index("Pattern1"), "toolIndex": index("Mirror1"), "operation": "join"
    });
    add_named_feature(world, "combine", args, "Combine1");
    assert_eq!(
        live_bodies(world).len(),
        before.len() - 1,
        "bodies after Combine"
    );
}

/// The edge at the front of the first plate, which stays one edge after the join.
fn measure_plate(world: &BddWorld) {
    let front = edge_at(world, "Combine1", [SIDE / 2.0, 0.0, 0.0]);
    let args = MeasureArgs {
        body_index: feature_body(world, "Combine1").index,
        type_: "length".into(),
        key_a: front,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let read = client.analysis().measure(&args);
    let read = read.unwrap_or_else(|cause| panic!("analysis.measure({args:?}): {cause}"));
    let wanted = SIDE * 10.0;
    assert!(
        (read.value - wanted).abs() <= SAME_CM,
        "expected {wanted} mm, got {read:?}"
    );
}

fn part_path(world: &mut BddWorld) -> String {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    folder.join("downstream.opd").to_string_lossy().into_owned()
}

/// A component and a drawing need the file of the part. The result is the number of the document.
fn save_part(world: &mut BddWorld) -> u64 {
    let path = part_path(world);
    let client = world.client().expect("wire client");
    let listed = client.documents().list().expect("documents.list");
    let documents = listed.documents.unwrap_or_default();
    let part = documents.iter().find(|document| document.active);
    let id = part.expect("the active part").id;
    let target = SaveDocumentAsArgs {
        document: id,
        new_full_document_name: path,
    };
    client
        .documents()
        .save_as(&target)
        .expect("documents.saveAs");
    id
}

fn create_document(world: &BddWorld, kind: &str) {
    let args = CreateDocumentArgs {
        type_: kind.into(),
        name: format!("Downstream {kind}"),
        sub_type: String::new(),
    };
    let client = world.client().expect("wire client");
    let made = client.documents().create(&args);
    made.unwrap_or_else(|cause| panic!("documents.create({args:?}): {cause}"));
}

fn activate(world: &BddWorld, id: u64) {
    let client = world.client().expect("wire client");
    let shown = client.documents().activate(&ActivateDocumentArgs { id });
    shown.unwrap_or_else(|cause| panic!("documents.activate({id}): {cause}"));
}

fn lifted(height: f64) -> Matrix {
    let mut cells = [0.0; 16];
    for diagonal in [0, 5, 10, 15] {
        cells[diagonal] = 1.0;
    }
    cells[11] = height;
    Matrix { cells }
}

/// A flush constraint between the same face of two components puts them at one height.
fn constrain_in_assembly(world: &BddWorld, part: u64) {
    let face = face_key(world, "Combine1");
    create_document(world, "assembly");
    let client = world.client().expect("wire client");
    let sides = [0.0, APART].map(|height| {
        let args = PlaceOccurrenceArgs {
            document: part,
            name: format!("Plate at {height}"),
            transform: lifted(height),
        };
        let placed = client.assembly().place(&args);
        let placed = placed.unwrap_or_else(|cause| panic!("assembly.place({args:?}): {cause}"));
        ConstraintGeomRef {
            occurrence: placed.occurrence.id,
            entity: face.clone(),
        }
    });
    let [a, b] = sides;
    let flush = AddFlushArgs { a, b, offset: 0.0 };
    let made = client.assembly_constraints().add_flush(&flush);
    made.unwrap_or_else(|cause| panic!("assemblyConstraints.addFlush({flush:?}): {cause}"));
    assert_one_height(world);
}

/// The components were `APART` from each other, and the constraint moved one of them.
fn assert_one_height(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.assembly().occurrences(&EmptyObject::default());
    let listed = listed.expect("assembly.occurrences").occurrences;
    let heights: Vec<f64> = listed
        .unwrap_or_default()
        .iter()
        .map(|component| component.transform.cells[11])
        .collect();
    assert!(
        matches!(heights[..], [a, b] if (a - b).abs() <= SAME_CM),
        "expected two components at one height, got {heights:?} cm"
    );
}

fn draw_view(world: &mut BddWorld) {
    let path = part_path(world);
    create_document(world, "drawing");
    let client = world.client().expect("wire client");
    let model = SetModelReferenceArgs {
        full_document_name: path,
    };
    let linked = client.drawing().set_model_reference(&model);
    linked.unwrap_or_else(|cause| panic!("drawing.setModelReference({model:?}): {cause}"));
    let view = AddBaseViewArgs {
        name: "TopView".into(),
        orientation: "top".into(),
        scale: 1.0,
        center_xmm: 150.0,
        center_ymm: 120.0,
        ..Default::default()
    };
    let added = client.drawing_views().add_base(&view);
    let added = added.unwrap_or_else(|cause| panic!("drawingViews.addBase({view:?}): {cause}"));
    assert!(
        added.view.visible_count > 0,
        "a view without lines: {added:?}"
    );
}

const FEATURES: [&str; 8] = [
    SURFACE, "Trim1", "Trim2", "Thicken1", "Fillet1", "Mirror1", "Pattern1", "Combine1",
];

/// Each feature is good, thus each command found its faces and edges.
#[then("every downstream command completes using standard B-Rep references")]
fn then_commands_used_references(world: &mut BddWorld) {
    let features = list_model_features(world);
    for name in FEATURES {
        let found = features.iter().find(|feature| feature.name == name);
        let health = found.map(|feature| feature.health.as_str());
        assert!(matches!(health, Some("" | "ok")), "{name}: {health:?}");
    }
}

/// Name, kind, and state of each feature, and all references of the bodies.
fn contents(world: &BddWorld) -> (Vec<[String; 3]>, Vec<String>) {
    let row = |it: FeatureInfo| [it.name, it.kind, it.health];
    let features = list_model_features(world).into_iter().map(row).collect();
    let keys = live_bodies(world).into_iter().flat_map(|body| {
        let faces = body.face_keys.unwrap_or_default();
        faces.into_iter().chain(body.edge_keys.unwrap_or_default())
    });
    (features, keys.collect())
}

#[then("save and reopen preserves every feature, parameter link and topological reference intact")]
fn then_reopened_part_is_equal(world: &mut BddWorld) {
    let before = (contents(world), parameters(world));
    save_close_and_reopen_active_part(world);
    let after = (contents(world), parameters(world));
    assert_eq!(after, before, "the part after save and reopen");
}

/// Name and expression of each parameter.
fn parameters(world: &BddWorld) -> Vec<[String; 2]> {
    let client = world.client().expect("wire client");
    let listed = client.parameters().list().expect("parameters.list");
    let rows = listed.parameters.unwrap_or_default().into_iter();
    rows.map(|row| [row.name, row.expression]).collect()
}
