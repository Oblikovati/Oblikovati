// SPDX-License-Identifier: GPL-2.0-only
//! The intersection of a flat face with a plane goes only to the border of the face (#4430).

use crate::sketch3d_and_shapes_coverage::{SeqGuids, call};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Point = [f64; 3];
type Curve = [Point; 2];

const FILE: &str = "/parts/plate.opd";

/// A plate of 40 x 30 x 20 mm around the origin, with a hole of 10 mm along the Z axis, and an
/// empty 3D sketch.
fn add_plate(host: &dyn Caller) {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Plate"}),
    );
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"].clone();
    let border =
        json!({"sketchIndex": sketch, "kind": "rectangle", "points": [[-2.0, -1.5], [2.0, 1.5]]});
    call(host, METHOD_SKETCH_ADD_ENTITY, border);
    let hole =
        json!({"sketchIndex": sketch, "kind": "circle", "points": [[0, 0]], "radius": "5 mm"});
    call(host, METHOD_SKETCH_ADD_ENTITY, hole);
    let args = json!({"sketchIndex": sketch, "distance": "20 mm"});
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": args}),
    );
    call(host, METHOD_SKETCH3_D_CREATE, json!({"name": "Space"}));
}

/// The key of the flat face at the height of 20 mm.
fn top_face(host: &dyn Caller) -> String {
    let keys = call(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let faces = keys["bodies"][0]["faces"]
        .as_array()
        .expect("faces")
        .clone();
    let mut keys = faces.iter().filter_map(|face| face["key"].as_str());
    let is_top = |key: &&str| {
        let request = json!({"bodyIndex": 0, "faceKey": key});
        let surface = call(host, METHOD_BODY_FACE_GEOMETRY, request)["surface"].clone();
        let part = |name: &str| surface[name][2].as_f64().unwrap_or_default();
        surface["kind"] == "plane" && part("origin") == 2.0 && part("normal").abs() == 1.0
    };
    keys.find(is_top).expect("a flat face at 20 mm").to_owned()
}

/// A work plane with this distance from an origin plane.
fn offset_plane(host: &dyn Caller, base: &str, offset: &str) -> String {
    let kind = oblikovati_api::types::WORK_PLANE_OFFSET.0;
    let plane = json!({"kind": kind, "refs": [format!("origin/plane/{base}")], "offset": offset});
    let plane = call(host, METHOD_WORK_PLANES_CREATE, plane);
    plane["ref"].as_str().expect("plane ref").to_owned()
}

fn intersect(host: &dyn Caller, face: &str, plane: &str) -> Result<Value, String> {
    let request = json!({"sketchIndex": 0, "kind": "intersection",
        "faceRefs": [face], "workRefs": [plane]});
    let raw = request.to_string();
    let reply = host.call(METHOD_SKETCH3_D_ADD_SURFACE_CURVE, raw.as_bytes());
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(serde_json::from_slice(&reply).expect("JSON"))
}

/// The ends of each intersection curve, the lower ones first.
fn curves(host: &dyn Caller) -> Vec<Curve> {
    let reply = call(host, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let entities = reply["entities"].as_array().expect("entities").iter();
    let found = entities.filter(|it| it["kind"] == "intersection");
    let mut found: Vec<Curve> = found
        .map(|it| {
            serde_json::from_value(it["points"].clone()).expect("two ends of a straight curve")
        })
        .collect();
    let order = |a: &Point, b: &Point| a.partial_cmp(b).expect("finite");
    found.iter_mut().for_each(|curve| curve.sort_by(order));
    found.sort_by(|a, b| order(&a[0], &b[0]));
    found
}

fn assert_curves(host: &dyn Caller, wanted: &[Curve]) {
    let found = curves(host);
    let parts = |curves: &[Curve]| curves.as_flattened().as_flattened().to_vec();
    let (got, want) = (parts(&found), parts(wanted));
    let is_near = got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1.0e-6); // tol:test
    assert!(
        got.len() == want.len() && is_near,
        "{found:?}, expected {wanted:?}"
    );
}

fn on_plate(test: impl Fn(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    add_plate(&host);
    test(&host);
}

/// The curves on both sides of the hole in the top face, at X = 0.
const BESIDE_HOLE: [Curve; 2] = [
    [[0.0, -1.5, 2.0], [0.0, -0.5, 2.0]],
    [[0.0, 0.5, 2.0], [0.0, 1.5, 2.0]],
];

#[test]
fn a_hole_makes_a_gap_in_the_curve_on_a_flat_face() {
    on_plate(|host| {
        intersect(host, &top_face(host), "yz").expect("intersection");
        assert_curves(host, &BESIDE_HOLE);
    });
}

#[test]
fn a_plane_through_an_edge_gives_that_edge() {
    on_plate(|host| {
        let plane = offset_plane(host, "yz", "20 mm");
        intersect(host, &top_face(host), &plane).expect("the edge of the face");
        assert_curves(host, &[[[2.0, -1.5, 2.0], [2.0, 1.5, 2.0]]]);
    });
}

#[test]
fn a_plane_beside_or_along_a_flat_face_is_refused() {
    on_plate(|host| {
        let face = top_face(host);
        for plane in [offset_plane(host, "yz", "30 mm"), "xy".into()] {
            let refused = intersect(host, &face, &plane).expect_err("no common curve");
            assert!(refused.contains("the surfaces do not meet"), "{refused}");
        }
        assert_curves(host, &[]);
    });
}

fn save_as(host: &dyn Caller) {
    let document = call(host, METHOD_DOCUMENTS_LIST, json!({}))["documents"][0]["id"].clone();
    let request = json!({"document": document, "newFullDocumentName": FILE});
    call(host, METHOD_DOCUMENTS_SAVE_AS, request);
}

/// Save what `build` makes, open the file in a new workspace, and give it to `test`.
fn after_opening(build: impl Fn(&dyn Caller), test: impl Fn(&dyn Caller)) {
    let files = MemoryDocumentFiles::default();
    let mut guids = SeqGuids::default();
    let mut ws = Workspace::new(files.clone());
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    add_plate(&host);
    build(&host);
    save_as(&host);
    let mut ws = Workspace::new(files);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": FILE}),
    );
    test(&host);
}

#[test]
fn the_curves_beside_a_hole_stay_after_save_and_open() {
    after_opening(
        |host| {
            intersect(host, &top_face(host), "yz").expect("intersection");
        },
        |host| assert_curves(host, &BESIDE_HOLE),
    );
}

/// An older version made this curve from the flat face. It has the same form in the file as the
/// curve of two work planes, which still have no border.
#[test]
fn a_long_curve_of_an_old_file_stays_as_it_is() {
    let long = [[[0.0, -10.0, 2.0], [0.0, 10.0, 2.0]]];
    after_opening(
        |host| {
            let plane = offset_plane(host, "xy", "20 mm");
            intersect(host, &plane, "yz").expect("two planes");
            assert_curves(host, &long);
        },
        |host| assert_curves(host, &long),
    );
}
