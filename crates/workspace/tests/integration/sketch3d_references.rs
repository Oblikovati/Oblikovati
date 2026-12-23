// SPDX-License-Identifier: GPL-2.0-only
//! References that a click gives to the 3D sketch commands (#4308).

use crate::sketch3d_and_shapes_coverage::{SeqGuids, call};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// A cylinder with a radius of 1 cm; its two round edges and its seam have keys.
fn add_cylinder(host: &dyn Caller) {
    let part = json!({"type": "part", "name": "Round"});
    call(host, METHOD_DOCUMENTS_CREATE, part);
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"].clone();
    let circle =
        json!({"sketchIndex": sketch, "kind": "circle", "points": [[0, 0]], "radius": "10 mm"});
    call(host, METHOD_SKETCH_ADD_ENTITY, circle);
    let args = json!({"sketchIndex": sketch, "distance": "20 mm"});
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": args}),
    );
    call(host, METHOD_SKETCH3_D_CREATE, json!({"name": "Space"}));
}

fn include(host: &dyn Caller, reference: &str) -> Result<Value, String> {
    let request = json!({"sketchIndex": 0, "refs": [reference]}).to_string();
    let reply = host.call(METHOD_SKETCH3_D_INCLUDE, request.as_bytes());
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(serde_json::from_slice(&reply).expect("JSON"))
}

#[test]
fn include_takes_a_position_and_refuses_a_round_edge_by_its_key() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    add_cylinder(&host);
    let point = include(&host, "1,2,3").expect("position");
    assert_eq!(point["healthy"], true, "{point}");
    let keys = call(&host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edges = keys["bodies"][0]["edges"].as_array().expect("edges");
    let answers = edges.iter().map(|edge| {
        let key = edge["key"].as_str().expect("key");
        include(&host, &format!("edge:{key}"))
    });
    let refused: Vec<String> = answers.filter_map(Result::err).collect();
    assert!(
        !refused.is_empty(),
        "a round edge has no exact copy in a 3D sketch"
    );
    for reason in refused {
        assert!(
            reason.contains("a point or a straight line, got a curve"),
            "{reason}"
        );
    }
}
