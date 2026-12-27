// SPDX-License-Identifier: GPL-2.0-only
//! The live host positions components on their real faces (#4380) and stops a drive at contact
//! of the real bodies (#4398).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::SelectorKind;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Two cubes of 1 cm in an assembly, both from one part with the parameter `size`. The first one
/// is at the origin and grounded, the second one is at (5, 3, 7).
pub(crate) struct Bench {
    pub(crate) workspace: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
    part: u64,
    assembly: u64,
    pub(crate) cubes: [u64; 2],
}

fn cube_part(host: &WorkspaceHost<'_, MemoryDocumentFiles>) -> u64 {
    let part = create_document(host, "part", "Cube");
    let size = json!({"name": "size", "expression": "10 mm"});
    call(host, METHOD_PARAMETERS_ADD, size);
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"].clone();
    let square = json!({
        "sketchIndex": sketch, "kind": "rectangle", "points": [[0, 0], [1, 1]],
    });
    call(host, METHOD_SKETCH_ADD_ENTITY, square);
    let args = json!({"sketchIndex": sketch, "distance": "size"});
    let extrude = json!({"kind": "extrude", "args": args});
    call(host, METHOD_FEATURES_ADD, extrude);
    part
}

impl Bench {
    pub(crate) fn open() -> Self {
        let mut workspace = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
        let part = cube_part(&host);
        call(&host, METHOD_DOCUMENTS_SAVE_AS, saved_as("cube.opd"));
        let assembly = create_document(&host, "assembly", "Top");
        let first = place(&host, part, "Cube:1", IDENTITY);
        let mut away = IDENTITY;
        (away[3], away[7], away[11]) = (5.0, 3.0, 7.0);
        let second = place(&host, part, "Cube:2", away);
        let ground = json!({"id": first, "grounded": true});
        call(&host, METHOD_ASSEMBLY_GROUND, ground);
        Self {
            workspace,
            guids,
            part,
            assembly,
            cubes: [first, second],
        }
    }

    pub(crate) fn call(&mut self, method: &str, request: Value) -> Value {
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, "test");
        call(&host, method, request)
    }

    fn refusal(&mut self, method: &str, request: Value) -> String {
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, "test");
        call_err(&host, method, request)
    }

    /// The reference of the face that a click along Z finds, as the window makes it.
    fn face(&mut self, at: [f64; 2], from_z: f64) -> Value {
        let line = [[at[0], at[1], from_z], [0.0, 0.0, -from_z.signum()]];
        let all = [([0.0, 1000.0], false)];
        let kind = SelectorKind::Face;
        let picked = self
            .workspace
            .pick_active_item(kind, line, &all, [0.1, 0.0]);
        let item = picked.unwrap().expect("a face");
        let parts: Vec<&str> = item.split(['/', ':']).collect();
        let occurrence: u64 = parts[1].parse().unwrap();
        json!({"occurrence": occurrence, "entity": parts[3]})
    }

    /// Put the lower face of the second cube on the upper face of the first one.
    pub(crate) fn stack(&mut self, offset: f64) -> Value {
        let (top, bottom) = (self.face([0.5, 0.5], 100.0), self.face([5.5, 3.5], -100.0));
        let mate = json!({"a": top, "b": bottom, "offset": offset, "solution": "opposed"});
        self.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, mate)["constraint"].clone()
    }

    fn position(&mut self, cube: usize) -> [f64; 3] {
        let id = self.cubes[cube];
        let listed = self.call(METHOD_ASSEMBLY_OCCURRENCES, json!({}));
        let rows = listed["occurrences"].as_array().unwrap();
        let row = rows.iter().find(|row| row["id"] == id).unwrap();
        let info: OccurrenceInfo = serde_json::from_value(row.clone()).unwrap();
        [3, 7, 11].map(|cell| info.transform.cells[cell])
    }

    pub(crate) fn assert_second_at(&mut self, expected: [f64; 3]) {
        let actual = self.position(1);
        let is_near = (0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1e-7);
        assert!(is_near, "{actual:?}, expected {expected:?}");
    }
}

fn saved_as(name: &str) -> Value {
    json!({"newFullDocumentName": name})
}

#[test]
fn a_mate_of_two_faces_moves_the_free_cube_onto_the_grounded_one() {
    let mut bench = Bench::open();
    let mate = bench.stack(0.0);
    assert_eq!(mate["health"], "healthy", "{mate}");
    bench.assert_second_at([5.0, 3.0, 1.0]);
    assert_eq!(bench.position(0), [0.0; 3]);
    let health = bench.call(METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, json!({}));
    // The cube still slides in two directions and turns about Z.
    assert_eq!(health["degreesOfFreedom"], 3, "{health}");
}

#[test]
fn an_offset_is_the_distance_and_one_undo_takes_all_back() {
    let mut bench = Bench::open();
    let mate = bench.stack(3.0);
    assert_eq!(mate["health"], "healthy", "{mate}");
    bench.assert_second_at([5.0, 3.0, 4.0]);
    let assembly = bench.workspace.active_document_id().unwrap();
    bench.workspace.undo(assembly).unwrap();
    bench.assert_second_at([5.0, 3.0, 7.0]);
    bench.workspace.redo(assembly).unwrap();
    bench.assert_second_at([5.0, 3.0, 4.0]);
}

#[test]
fn a_key_that_names_no_geometry_is_refused_and_changes_nothing() {
    let mut bench = Bench::open();
    let top = bench.face([0.5, 0.5], 100.0);
    let unknown = json!({"occurrence": bench.cubes[1], "entity": "00ff"});
    let mate = json!({"a": top, "b": unknown, "offset": 0});
    let refused = bench.refusal(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, mate);
    assert!(refused.contains("00ff"), "{refused}");
    bench.assert_second_at([5.0, 3.0, 7.0]);
    let listed = bench.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    let rows = listed["constraints"].as_array();
    assert!(rows.is_none_or(Vec::is_empty), "{listed}");
}

#[test]
fn a_changed_part_moves_the_cube_that_stands_on_it() {
    let mut bench = Bench::open();
    bench.stack(0.0);
    let (part, assembly) = (bench.part, bench.assembly);
    bench.call(METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    let taller = json!({"name": "size", "expression": "25 mm"});
    bench.call(METHOD_PARAMETERS_SET, taller);
    bench.call(METHOD_DOCUMENTS_ACTIVATE, json!({"id": assembly}));
    bench.assert_second_at([5.0, 3.0, 2.5]);
}

#[test]
fn a_saved_assembly_keeps_its_relationships() {
    let mut bench = Bench::open();
    bench.stack(0.0);
    bench.call(METHOD_DOCUMENTS_SAVE_AS, saved_as("top.oad"));
    let assembly = bench.assembly;
    bench.call(METHOD_DOCUMENTS_CLOSE, json!({"id": assembly}));
    let opened = json!({"fullDocumentName": "top.oad"});
    bench.call(METHOD_DOCUMENTS_OPEN, opened);
    let listed = bench.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    let mate = &listed["constraints"][0];
    assert_eq!(
        (&mate["type"], &mate["health"]),
        (&json!("mate"), &json!("healthy")),
        "{listed}"
    );
    // The mate brings a component back that a user moves away from its face.
    let mut away = IDENTITY;
    (away[3], away[11]) = (2.0, 9.0);
    let transform = json!({"id": bench.cubes[1], "transform": away});
    bench.call(METHOD_ASSEMBLY_TRANSFORM, transform);
    bench.assert_second_at([2.0, 0.0, 1.0]);
}

#[test]
fn a_drive_stops_where_the_real_bodies_meet() {
    let mut bench = Bench::open();
    let [first, second] = bench.cubes;
    let axis = |cube: u64| json!({"occurrence": cube, "entity": "X Axis"});
    let slider = json!({"a": axis(first), "b": axis(second), "gap": 0});
    let joint = bench.call(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, slider)["joint"]["id"].clone();
    let settings = json!({"start": 5, "end": 0, "step": 0.5, "collisionDetection": true});
    let request = json!({"joint": joint, "settings": settings});
    let result = bench.call(METHOD_ASSEMBLY_DRIVE_PREVIEW, request);
    assert_eq!(result["stoppedByCollision"], true, "{result}");
    let last = result["frames"].as_array().unwrap().last().unwrap().clone();
    // The cubes touch at 1 cm, thus the first position with a common volume is 0.5 cm.
    assert_eq!(last["value"], 0.5);
}
