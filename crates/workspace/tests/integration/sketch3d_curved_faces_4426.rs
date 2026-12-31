// SPDX-License-Identifier: GPL-2.0-only
//! Curves of a 3D sketch on a face that is not flat (#4426).

use crate::sketch3d_and_shapes_coverage::{SeqGuids, call};
use crate::sketch3d_references::add_cylinder;
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Point = [f64; 3];

/// Run `test` on a cylinder with a radius of 1 cm from z = 0 to z = 2, with the name of its
/// round face.
fn on_cylinder(test: impl Fn(&dyn Caller, &str)) -> Workspace<MemoryDocumentFiles> {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    add_cylinder(&host);
    let keys = call(&host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let faces = keys["bodies"][0]["faces"].as_array().expect("faces");
    let is_round = |key: &&str| {
        let request = json!({"bodyIndex": 0, "faceKey": key});
        call(&host, METHOD_BODY_FACE_GEOMETRY, request)["surface"]["kind"] == "cylinder"
    };
    let round = faces.iter().filter_map(|face| face["key"].as_str());
    test(&host, round.clone().find(is_round).expect("a round face"));
    ws
}

/// The points through which the 3D sketch draws its first curve on a face.
fn drawn_on_face(ws: &Workspace<MemoryDocumentFiles>) -> Vec<Point> {
    let id = ws.active_document_id().expect("active");
    let part = ws.document(id).expect("document").as_part().expect("part");
    let sketch = &part.document().sketches().spatial_sketches()[0];
    let curve = &sketch.curves_on_face()[0];
    sketch.curve_on_face_samples(curve).expect("samples")
}

fn add_line(host: &dyn Caller, points: [Point; 2]) -> u64 {
    let request = json!({"sketchIndex": 0, "kind": "line", "points": points});
    let line = call(host, METHOD_SKETCH3_D_ADD_ENTITY, request);
    line["entityId"].as_u64().expect("line id")
}

fn surface_curve(host: &dyn Caller, mut request: Value) -> Result<Value, String> {
    request["sketchIndex"] = json!(0);
    let raw = request.to_string();
    let reply = host.call(METHOD_SKETCH3_D_ADD_SURFACE_CURVE, raw.as_bytes());
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(serde_json::from_slice(&reply).expect("JSON"))
}

/// The points of each curve of `kind` in the 3D sketch.
fn curves(host: &dyn Caller, kind: &str) -> Vec<Vec<Point>> {
    let reply = call(host, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let entities = reply["entities"].as_array().expect("entities").iter();
    let found = entities.filter(|it| it["kind"] == kind);
    found
        .map(|it| serde_json::from_value(it["points"].clone()).expect("points"))
        .collect()
}

fn assert_on_cylinder(path: &[Point]) {
    for [x, y, _] in path {
        assert!((x.hypot(*y) - 1.0).abs() < 1e-6, "[{x}, {y}]");
    }
}

fn assert_near(got: Point, want: Point) {
    let is_near = got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6);
    assert!(is_near, "{got:?}, expected {want:?}");
}

#[test]
fn a_plane_along_the_axis_cuts_a_cylinder_in_two_lines() {
    on_cylinder(|host, face| {
        let request = json!({"kind": "intersection", "faceRefs": [face], "workRefs": ["xz"]});
        surface_curve(host, request).expect("intersection");
        let mut sides: Vec<f64> = curves(host, "intersection")
            .iter()
            .map(|path| {
                assert_eq!(path.len(), 2, "a straight line: {path:?}");
                assert!((path[0][2] - path[1][2]).abs() > 2.0 - 1e-6, "{path:?}");
                path[0][0]
            })
            .collect();
        sides.sort_by(f64::total_cmp);
        assert_eq!(sides.len(), 2);
        assert!((sides[0] + 1.0).abs() < 1e-6 && (sides[1] - 1.0).abs() < 1e-6);
    });
}

#[test]
fn a_plane_across_the_axis_cuts_a_cylinder_in_one_closed_curve() {
    on_cylinder(|host, face| {
        let plane = json!({"kind": oblikovati_api::types::WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xy"], "offset": "10 mm"});
        let plane = call(host, METHOD_WORK_PLANES_CREATE, plane);
        let plane = plane["ref"].as_str().expect("plane ref");
        let request = json!({"kind": "intersection", "faceRefs": [face], "workRefs": [plane]});
        surface_curve(host, request).expect("intersection");
        let [path] = &curves(host, "intersection")[..] else {
            panic!("the seam must not divide the curve");
        };
        assert_on_cylinder(path);
        assert_near(path[0], path[path.len() - 1]);
        assert!(path.iter().all(|at| (at[2] - 1.0).abs() < 1e-6));
        let chords = path
            .array_windows()
            .map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]));
        let length: f64 = chords.sum();
        assert!((length - std::f64::consts::TAU).abs() < 1e-2, "{length} cm");
    });
}

#[test]
fn a_line_goes_to_the_nearest_points_of_a_cylinder() {
    on_cylinder(|host, face| {
        let line = add_line(host, [[-0.5, -2.0, 1.0], [0.5, -2.0, 1.0]]);
        let request =
            json!({"kind": "projectToSurface", "faceRefs": [face], "sourceEntityId": line});
        surface_curve(host, request).expect("projection");
        let path = &curves(host, "projectToSurface")[0];
        assert_on_cylinder(path);
        let radius = 0.5_f64.hypot(2.0);
        assert_near(path[0], [-0.5 / radius, -2.0 / radius, 1.0]);
        assert_near(path[path.len() / 2], [0.0, -1.0, 1.0]);
    });
}

#[test]
fn a_line_goes_along_a_vector_to_the_near_side_of_a_cylinder() {
    on_cylinder(|host, face| {
        let line = add_line(host, [[-0.5, -2.0, 1.0], [0.5, -2.0, 1.0]]);
        let mut request = json!({"kind": "projectToSurface", "faceRefs": [face],
            "sourceEntityId": line, "projectionType": "alongVector", "projectDirection": [0, 1, 0]});
        surface_curve(host, request.clone()).expect("projection");
        let path = &curves(host, "projectToSurface")[0];
        assert_on_cylinder(path);
        assert_near(path[0], [-0.5, -(0.75_f64.sqrt()), 1.0]);
        request["sourceEntityId"] = json!(add_line(host, [[3.0, -2.0, 1.0], [4.0, -2.0, 1.0]]));
        let missed = surface_curve(host, request).expect_err("the line is beside the cylinder");
        assert!(missed.contains("does not meet the surface"), "{missed}");
    });
}

#[test]
fn a_wrapped_line_keeps_its_length() {
    on_cylinder(|host, face| {
        let plane = json!({"kind": oblikovati_api::types::WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xz"], "offset": "10 mm"});
        let plane = call(host, METHOD_WORK_PLANES_CREATE, plane);
        let plane = plane["ref"].as_str().expect("plane ref");
        let line = add_line(host, [[0.0, -1.0, 1.0], [1.0, -1.0, 1.0]]);
        let request = json!({"kind": "projectToSurface", "faceRefs": [face],
            "sourceEntityId": line, "projectionType": "wrap", "wrapPlaneRef": plane});
        surface_curve(host, request).expect("wrap");
        let path = &curves(host, "projectToSurface")[0];
        assert_on_cylinder(path);
        let chords = path
            .array_windows()
            .map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]));
        let length: f64 = chords.sum();
        assert!((length - 1.0).abs() < 1e-4, "{length} cm");
    });
}

#[test]
fn a_curve_in_the_parameters_of_a_cylinder_is_on_the_cylinder() {
    on_cylinder(|host, face| {
        let request = json!({"kind": "onFace", "faceRefs": [face], "uv": [0, 0.5, 1, 1.5]});
        surface_curve(host, request).expect("curve on face");
        let path = &curves(host, "onFace")[0];
        assert_on_cylinder(path);
        assert_eq!(path.len(), 2);
        let odd = json!({"kind": "onFace", "faceRefs": [face], "uv": [0, 0.5, 1]});
        let refused = surface_curve(host, odd).expect_err("an odd number of parameters");
        assert!(refused.contains("[u, v] pairs"), "{refused}");
    });
}

#[test]
fn a_curve_on_a_cylinder_follows_the_face_between_its_points() {
    let ws = on_cylinder(|host, face| {
        let request = json!({"kind": "onFace", "faceRefs": [face], "uv": [0, 0, 3, 1, 0, 2]});
        surface_curve(host, request).expect("curve on face");
        assert_eq!(curves(host, "onFace")[0].len(), 3, "the fit points");
    });
    let path = drawn_on_face(&ws);
    assert!(path.len() > 20, "{} points", path.len());
    assert_on_cylinder(&path);
}

/// The picture of the open command and the finished curve are the same path (#4430).
#[test]
fn the_preview_of_a_curve_on_a_face_is_the_finished_curve() {
    let name = std::cell::RefCell::new(String::new());
    let mut ws = on_cylinder(|host, face| {
        let request = json!({"kind": "onFace", "faceRefs": [face], "uv": [0, 0, 3, 1, 0, 2]});
        surface_curve(host, request).expect("curve on face");
        face.clone_into(&mut name.borrow_mut());
    });
    let face = format!("face:{}", name.borrow());
    let uv = [[0.0, 0.0], [3.0, 1.0], [0.0, 2.0]];
    let preview = ws.face_curve_points(&face, &uv).expect("preview");
    assert_eq!(preview, drawn_on_face(&ws));
    assert_eq!(
        ws.face_curve_points(&face, &uv[..1]).expect("one point"),
        [[0.0; 3]; 0]
    );
    let unknown = ws.face_curve_points("face:0a0b", &uv).expect_err("no face");
    let cause = unknown.to_string();
    assert!(cause.contains("expected a face"), "{cause}");
    let wrong = ws.face_curve_points("face:xyz", &uv).expect_err("no key");
    assert!(wrong.to_string().contains("\"xyz\""), "{wrong}");
}
