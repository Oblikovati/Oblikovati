// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber steps exercising real Martensite B-Rep extrusion,
//! feature edit, physical properties, reference keys, and transactional undo/redo over the public wire.

use crate::{input::InputChannelProvenance, world::BddWorld};
use cucumber::{then, when};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, BodyPhysicalPropertiesArgs, EditFeatureArgs, FeatureRefArgs, ScalarEdit,
    },
};
use serde_json::{Value, json};

const VOLUME_TOL_CM3: f64 = 1.0e-2;

#[when(expr = "I extrude the active sketch by {string}")]
fn extrude_active_sketch(world: &mut BddWorld, distance: String) {
    let sid = world
        .sketch
        .active_sketch_index
        .expect("active sketch index");
    world
        .record_input(
            format!("features.add(extrude,{distance})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let raw_args = serde_json::to_string(&json!({"sketch": sid, "distance": distance})).unwrap();
    let args = JsonValue::parse(&raw_args).expect("valid extrude JSON args");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args,
        })
        .expect("features.add(extrude) should succeed");
    let val: Value = serde_json::to_value(&reply).unwrap_or(Value::Null);
    let id = val["id"].as_i64().or_else(|| val["feature"]["id"].as_i64());
    world.part.last_feature_id = id;
}

#[when(expr = "I edit the last feature distance to {string}")]
fn edit_last_feature_distance(world: &mut BddWorld, distance: String) {
    let id = world
        .part
        .last_feature_id
        .expect("last feature id recorded");
    let value_cm = parse_length_cm(&distance).expect("valid distance expression");
    world
        .record_input(
            format!("features.edit({id},{distance})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .features()
        .edit(&EditFeatureArgs {
            id: id as u64,
            scalars: Some(vec![ScalarEdit {
                index: 0,
                value: format!("{value_cm:.6}"),
            }]),
            repick: None,
            args: JsonValue::default(),
        })
        .expect("features.edit should succeed");
}

fn parse_length_cm(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if let Some(mm) = trimmed.strip_suffix("mm") {
        let v: f64 = mm
            .trim()
            .parse()
            .map_err(|e| format!("parse mm {raw:?}: {e}"))?;
        return Ok(v / 10.0);
    }
    if let Some(cm) = trimmed.strip_suffix("cm") {
        return cm
            .trim()
            .parse()
            .map_err(|e| format!("parse cm {raw:?}: {e}"));
    }
    trimmed
        .parse()
        .map_err(|e| format!("parse length {raw:?}: {e}"))
}

#[when("I undo the last transaction")]
fn undo_transaction(world: &mut BddWorld) {
    world
        .record_input("transaction.undo", InputChannelProvenance::PublicWireApi)
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transaction.undo should succeed");
}

#[when("I redo the last transaction")]
fn redo_transaction(world: &mut BddWorld) {
    world
        .record_input("transaction.redo", InputChannelProvenance::PublicWireApi)
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transaction.redo should succeed");
}

#[then(expr = "the solid body has volume approximately {float} cm3 and {int} faces")]
fn assert_body_volume_and_faces(world: &mut BddWorld, expected_vol: f64, expected_faces: i64) {
    let client = world.client().expect("wire client");
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps should succeed");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed");
    let face_count = bodies
        .bodies
        .as_deref()
        .and_then(|list| list.first())
        .map(|b| b.faces)
        .unwrap_or(0);
    let volume_cm3 = props.volume_mm3 / 1000.0;
    let area_cm2 = props.surface_area_mm2 / 100.0;
    world.part.last_volume_cm3 = Some(volume_cm3);
    world.part.last_area_cm2 = Some(area_cm2);
    world.part.last_face_count = Some(face_count);
    assert!(
        (volume_cm3 - expected_vol).abs() < VOLUME_TOL_CM3,
        "expected volume ~{expected_vol} cm^3, got {volume_cm3} cm^3"
    );
    assert_eq!(
        face_count, expected_faces,
        "expected {expected_faces} B-Rep faces, got {face_count}"
    );
}

#[then("the model reference keys report at least 1 persistent key")]
fn assert_reference_keys(world: &mut BddWorld) {
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.referenceKeys should succeed");
    let count = keys.bodies.unwrap_or_default().len();
    world.part.reference_key_count = count;
    assert!(
        count >= 1,
        "expected at least 1 reference key body, got {count}"
    );
}

#[then(expr = "the last feature detail reports kind {string}")]
fn assert_last_feature_kind(world: &mut BddWorld, expected_kind: String) {
    let id = world
        .part
        .last_feature_id
        .expect("last feature id recorded");
    let detail = world
        .client()
        .expect("wire client")
        .features()
        .get(&FeatureRefArgs { id: id as u64 })
        .expect("features.get should succeed");
    assert_eq!(detail.feature.feature_info.kind, expected_kind);
}
