// SPDX-License-Identifier: GPL-2.0-only
//! Extended black-box Assembly BDD driver helpers for constraints and joints over live
//! `oblikovati-api` wire endpoints (`assemblyConstraints.*`, `assemblyJoints.*`; #4302).

use crate::{
    assembly_state::RelationshipSnapshot, steps::drawing::driver::wire_call, world::BddWorld,
};
use oblikovati_api::wire::{
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT, METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY, METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
    METHOD_ASSEMBLY_JOINTS_ADD_BALL, METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
    METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL, METHOD_ASSEMBLY_JOINTS_SET_STATE,
};
use serde_json::{Value, json};

/// Build a canonical live `ConstraintGeomRef` payload for occurrence `occ_id`.
pub fn geom_ref(occ_id: u64, entity: &str, kind: &str, dir: [f64; 3]) -> Value {
    json!({
        "occurrence": occ_id,
        "entity": entity,
        "kind": kind,
        "point": [0.0, 0.0, 0.0],
        "direction": dir,
    })
}

/// Create a live assembly constraint (`mate`, `flush`, `angle`, `tangent`, `insert`, `symmetry`).
pub fn add_constraint_live(world: &mut BddWorld, kind: &str, value: f64) -> RelationshipSnapshot {
    let (id1, name1, id2, name2) = first_two_occurrences(world);
    let a = geom_ref(id1, "face:1", "face", [0.0, 0.0, 1.0]);
    let b = geom_ref(id2, "face:2", "face", [0.0, 0.0, -1.0]);
    let (method, payload) = match kind {
        "mate" => (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
            json!({ "a": a, "b": b, "offset": value }),
        ),
        "flush" => (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
            json!({ "a": a, "b": b, "offset": value }),
        ),
        "angle" => (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
            json!({ "a": a, "b": b, "angle": value, "solution": "directed" }),
        ),
        "tangent" => (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
            json!({ "a": a, "b": b, "inside": false }),
        ),
        "insert" => (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
            json!({ "a": a, "b": b, "offset": value, "aligned": true }),
        ),
        "symmetry" => (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
            json!({ "a": a, "b": b, "plane": geom_ref(id1, "plane:yz", "plane", [1.0, 0.0, 0.0]) }),
        ),
        other => panic!("unsupported constraint kind {other:?}"),
    };
    let reply = wire_call(world, method, payload);
    let snap = relationship_from_reply(&reply["constraint"], kind, &name1, &name2, value);
    world.assembly.relationships.push(snap.clone());
    snap
}

/// Create a live assembly joint (`rigid`, `rotational`, `ball`) with optional `gap_cm`.
pub fn add_joint_live(world: &mut BddWorld, kind: &str, gap_cm: f64) -> RelationshipSnapshot {
    let (id1, name1, id2, name2) = first_two_occurrences(world);
    let method = match kind {
        "rigid" => METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        "rotational" => METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        "ball" => METHOD_ASSEMBLY_JOINTS_ADD_BALL,
        other => panic!("unsupported joint kind {other:?}"),
    };
    let reply = wire_call(
        world,
        method,
        json!({
            "a": geom_ref(id1, "face:1", "face", [0.0, 0.0, 1.0]),
            "b": geom_ref(id2, "face:2", "face", [0.0, 0.0, -1.0]),
            "gap": gap_cm,
        }),
    );
    let snap = relationship_from_reply(&reply["joint"], kind, &name1, &name2, gap_cm * 10.0);
    world.assembly.relationships.push(snap.clone());
    snap
}

/// Update live gap (in mm) on the latest joint via `assemblyJoints.setState`.
pub fn set_latest_joint_gap_mm(world: &mut BddWorld, gap_mm: f64) {
    let id = world
        .assembly
        .relationships
        .last()
        .map(|r| r.id)
        .expect("latest joint");
    wire_call(
        world,
        METHOD_ASSEMBLY_JOINTS_SET_STATE,
        json!({ "id": id, "gap": gap_mm / 10.0 }),
    );
    if let Some(rel) = world.assembly.relationships.last_mut() {
        rel.offset_mm = gap_mm;
    }
}

fn first_two_occurrences(world: &BddWorld) -> (u64, String, u64, String) {
    assert!(
        world.assembly.occurrences.len() >= 2,
        "expected at least 2 occurrences, got {}",
        world.assembly.occurrences.len()
    );
    let o1 = &world.assembly.occurrences[0];
    let o2 = &world.assembly.occurrences[1];
    (o1.id, o1.name.clone(), o2.id, o2.name.clone())
}

fn relationship_from_reply(
    node: &Value,
    kind: &str,
    first: &str,
    second: &str,
    offset_mm: f64,
) -> RelationshipSnapshot {
    let id = node["id"].as_i64().unwrap_or(1);
    let name = node["name"].as_str().unwrap_or(kind).to_owned();
    RelationshipSnapshot {
        id,
        name,
        kind: kind.into(),
        first: first.into(),
        second: second.into(),
        suppressed: false,
        visible: false,
        flipped: false,
        offset_mm,
        limits_enabled: false,
        min_value: None,
        max_value: None,
        status: "healthy".into(),
    }
}
