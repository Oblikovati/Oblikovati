// SPDX-License-Identifier: GPL-2.0-only
//! A sketch of an assembly is drawn through the host, and its features machine the components
//! (#4428).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Blocks of 2 cm at x = 0 and x = 4.
fn on_two_blocks(check: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    place(&host, part, "Block:1", IDENTITY);
    place(&host, part, "Block:2", at_x(4.0));
    check(&host);
}

fn new_sketch(host: &dyn Caller) -> Value {
    call(host, METHOD_SKETCH_CREATE, json!({"plane": "XY"}))["sketchIndex"].clone()
}

fn add_circle(host: &dyn Caller, sketch: &Value, center: [f64; 2]) -> Value {
    let circle = json!({
        "sketchIndex": sketch, "kind": "circle", "points": [center], "radius": "5 mm",
    });
    call(host, METHOD_SKETCH_ADD_ENTITY, circle)
}

fn cut(host: &dyn Caller, sketch: &Value) -> Value {
    let cut = json!({
        "sketchIndex": sketch, "profileIndex": 0, "distance": 2, "operation": "cut",
    });
    call(host, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, cut)["feature"].clone()
}

fn assert_removed_cm3(host: &dyn Caller, removed: f64) {
    let request = json!({"includeAssembly": true});
    let mass = call(host, METHOD_ANALYSIS_MASS_PROPERTIES, request);
    let volume = mass["volumeMm3"].as_f64().unwrap() / 1000.0;
    assert!((volume - (16.0 - removed)).abs() < 1e-6, "{volume}");
}

fn round_hole(radius: f64) -> f64 {
    std::f64::consts::PI * radius * radius * 2.0
}

#[test]
fn a_sketch_of_an_assembly_cuts_its_components() {
    on_two_blocks(|host| {
        let sketch = new_sketch(host);
        add_circle(host, &sketch, [5.0, 1.0]);
        let profiles = call(host, METHOD_SKETCH_PROFILES, json!({"sketchIndex": sketch}));
        assert_eq!(
            profiles["profiles"].as_array().unwrap().len(),
            1,
            "{profiles}"
        );
        let feature = cut(host, &sketch);
        assert!(feature.get("health").is_none(), "{feature}");
        assert_removed_cm3(host, round_hole(0.5));
    });
}

#[test]
fn a_parameter_of_the_assembly_drives_the_cut() {
    on_two_blocks(|host| {
        let sketch = new_sketch(host);
        let circle = add_circle(host, &sketch, [1.0, 1.0]);
        cut(host, &sketch);
        assert_removed_cm3(host, round_hole(0.5));
        let dimension = json!({
            "sketchIndex": sketch, "kind": "radius",
            "entities": [circle["entityId"]], "expression": "5 mm",
        });
        let added = call(host, METHOD_SKETCH_ADD_DIMENSION, dimension);
        assert_removed_cm3(host, round_hole(0.5));
        let name = &added["parameter"];
        let wider = json!({"name": name, "expression": "8 mm"});
        call(host, METHOD_PARAMETERS_SET, wider);
        assert_removed_cm3(host, round_hole(0.8));
        let entities = call(host, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": sketch}));
        let rows = entities["entities"].as_array().unwrap();
        let circle = rows.iter().find(|row| row["kind"] == "circle").unwrap();
        let radius = circle["radius"].as_f64().unwrap();
        assert!((radius - 0.8).abs() < 1e-7, "{circle}");
    });
}

#[test]
fn undo_takes_one_sketch_change_back() {
    on_two_blocks(|host| {
        let sketch = new_sketch(host);
        add_circle(host, &sketch, [1.0, 1.0]);
        let count = || {
            let listed = call(host, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": sketch}));
            listed["entities"].as_array().unwrap().len()
        };
        let drawn = count();
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert!(count() < drawn);
        call(host, METHOD_TRANSACTION_REDO, json!({}));
        assert_eq!(count(), drawn);
    });
}

#[test]
fn a_plane_that_the_assembly_does_not_have_is_refused() {
    on_two_blocks(|host| {
        let refused = call_err(host, METHOD_SKETCH_CREATE, json!({"plane": "plane/7"}));
        assert!(refused.contains("plane/7"), "{refused}");
    });
}
