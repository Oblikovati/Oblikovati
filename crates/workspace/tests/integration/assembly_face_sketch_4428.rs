// SPDX-License-Identifier: GPL-2.0-only
//! A sketch on the face of a component, and a cut that goes into the material (#4428).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Files = MemoryDocumentFiles;

/// Do host calls on the workspace.
fn hosted<T>(ws: &mut Workspace<Files>, work: impl FnOnce(&dyn Caller) -> T) -> T {
    let mut guids = SeqGuids::default();
    work(&WorkspaceHost::new(ws, &mut guids, "test"))
}

/// Blocks of 2 cm at x = 0 and x = 4, and the face of the second one with a normal along +Z.
fn two_blocks() -> (Workspace<Files>, String) {
    let mut ws = Workspace::new(Files::default());
    let keys = hosted(&mut ws, |host| {
        let part = create_block_part(host, "Block", None);
        let bodies = call(host, METHOD_BODY_LIST, json!({}));
        create_document(host, "assembly", "Top");
        place(host, part, "Block:1", IDENTITY);
        place(host, part, "Block:2", at_x(4.0));
        bodies["bodies"][0]["faceKeys"].as_array().unwrap().clone()
    });
    let item = |key: &Value| format!("occurrence/2/face:{}", key.as_str().unwrap());
    let mut items = keys.iter().map(item);
    let is_top = |item: &String| {
        let plane = ws.item_plane(item);
        plane.is_ok_and(|[_, normal]| normal[2] > 0.9)
    };
    let top = items.find(is_top).expect("a top face");
    (ws, top)
}

fn sketch_with_circle(ws: &mut Workspace<Files>, plane: &str) -> Value {
    hosted(ws, |host| {
        let made = call(host, METHOD_SKETCH_CREATE, json!({"plane": plane}));
        let sketch = made["sketchIndex"].clone();
        let circle = json!({
            "sketchIndex": sketch, "kind": "circle", "points": [[0, 0]], "radius": "2 mm",
        });
        call(host, METHOD_SKETCH_ADD_ENTITY, circle);
        sketch
    })
}

fn volume_cm3(ws: &mut Workspace<Files>) -> f64 {
    let request = json!({"includeAssembly": true});
    let mass = hosted(ws, |host| {
        call(host, METHOD_ANALYSIS_MASS_PROPERTIES, request)
    });
    mass["volumeMm3"].as_f64().unwrap() / 1000.0
}

fn extrude(ws: &mut Workspace<Files>, sketch: &Value, reversed: bool) {
    let args = AddAssemblyExtrudeArgs {
        sketch_index: sketch.as_i64().unwrap(),
        profile_index: 0,
        distance: 1.0,
        operation: "cut".into(),
    };
    ws.add_assembly_extrude(&args, reversed).expect("extruded");
}

#[test]
fn only_a_reversed_cut_from_a_face_goes_into_the_material() {
    let (mut ws, face) = two_blocks();
    let sketch = sketch_with_circle(&mut ws, &face);
    extrude(&mut ws, &sketch, false);
    let outward = volume_cm3(&mut ws);
    assert!((outward - 16.0).abs() < 1e-6, "{outward}");
    extrude(&mut ws, &sketch, true);
    let inward = volume_cm3(&mut ws);
    assert!(inward < 16.0 - 1e-3, "{inward}");
}

#[test]
fn undo_takes_the_extrusion_back_in_one_step() {
    let (mut ws, face) = two_blocks();
    let sketch = sketch_with_circle(&mut ws, &face);
    extrude(&mut ws, &sketch, true);
    hosted(&mut ws, |host| {
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        let listed = call(host, METHOD_ASSEMBLY_FEATURES_LIST, json!({}));
        let features = listed["features"].as_array().map_or(0, Vec::len);
        assert_eq!(features, 0, "{listed}");
        let sketches = call(host, METHOD_SKETCH_LIST, json!({}));
        assert_eq!(sketches["sketches"].as_array().unwrap().len(), 1);
    });
}

#[test]
fn the_profile_of_an_assembly_sketch_has_an_outline() {
    let (mut ws, _) = two_blocks();
    sketch_with_circle(&mut ws, "XY");
    let id = ws.sketch_at_wire_index(0).expect("a sketch");
    let outline = ws.item_outline(&format!("sketch:{id}/profile/0"));
    assert!(!outline.expect("an outline").is_empty());
}

#[test]
fn a_face_that_the_component_does_not_have_is_refused() {
    let (mut ws, _) = two_blocks();
    let refused = hosted(&mut ws, |host| {
        let plane = json!({"plane": "occurrence/2/face:nothing"});
        call_err(host, METHOD_SKETCH_CREATE, plane)
    });
    assert!(refused.contains("nothing"), "{refused}");
}
