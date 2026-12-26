// SPDX-License-Identifier: GPL-2.0-only
//! The keys, the facets, and the normals of a body agree on the order and the side of its faces.
use crate::{
    combine_and_thin_feature::{add_rect_body_mm, assert_close},
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        BodyInfo, CalculateFacetsArgs, FaceEvaluateArgs, FaceFacetsArgs, FacetSetResult,
        METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
    },
};
use serde_json::{Value, json};

type Triangle = [[f64; 3]; 3];

fn add_feature(part: &mut TestPart, kind: &str, args: Value) {
    let payload = json!({"kind": kind, "args": args});
    let added = call(&part.host(), METHOD_FEATURES_ADD, payload);
    assert_eq!(
        added["health"].as_str().unwrap_or(""),
        "",
        "{kind}: {added}"
    );
}

/// Extrude circles with the same center by 6 mm; the second circle is a bore.
fn extrude_circles(part: &mut TestPart, plane: &str, radii_mm: &[f64]) {
    let host = part.host();
    let sketch = call(&host, METHOD_SKETCH_CREATE, json!({"plane": plane}));
    let sketch = sketch["sketchIndex"].clone();
    for radius in radii_mm {
        let circle = json!({
            "sketchIndex": sketch, "kind": "circle", "points": [[0.0, 0.0]],
            "radius": format!("{radius} mm")
        });
        call(&host, METHOD_SKETCH_ADD_ENTITY, circle);
    }
    let args = json!({
        "sketchIndex": sketch, "profileIndex": 0, "distance": "6 mm", "operation": "new"
    });
    add_feature(part, "extrude", args);
}

fn only_body(part: &mut TestPart) -> BodyInfo {
    let listed = part.client().body().list(&EmptyObject {}).expect("list");
    let mut bodies = listed.bodies.unwrap_or_default();
    assert_eq!(bodies.len(), 1);
    bodies.remove(0)
}

/// The triangles of each face group.
fn groups(set: &FacetSetResult) -> Vec<Vec<Triangle>> {
    let points = set.vertex_coordinates.as_ref().unwrap();
    let corner = |index: &i64| {
        let start = usize::try_from(*index).unwrap() * 3;
        [points[start], points[start + 1], points[start + 2]]
    };
    let mut indices = set.vertex_indices.as_ref().unwrap().iter().map(corner);
    let counts = set.index_count_per_face.as_ref().unwrap();
    let triangles = |count: &i64| {
        (0..count / 3)
            .map(|_| std::array::from_fn(|_| indices.next().unwrap()))
            .collect()
    };
    counts.iter().map(triangles).collect()
}

fn area_vector(triangles: &[Triangle]) -> [f64; 3] {
    let mut total = [0.0; 3];
    for [a, b, c] in triangles {
        let (u, v): ([f64; 3], [f64; 3]) = (
            std::array::from_fn(|i| b[i] - a[i]),
            std::array::from_fn(|i| c[i] - a[i]),
        );
        total[0] += (u[1] * v[2] - u[2] * v[1]) / 2.0;
        total[1] += (u[2] * v[0] - u[0] * v[2]) / 2.0;
        total[2] += (u[0] * v[1] - u[1] * v[0]) / 2.0;
    }
    total
}

/// Six times the volume below the triangles; it identifies the place and the side of a face.
fn signed_volume(triangles: &[Triangle]) -> f64 {
    let corner_volume = |triangle: &Triangle| {
        let [a, b, c] = triangle;
        a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0])
    };
    triangles.iter().map(corner_volume).sum()
}

/// Compare group i of the body with the facets of face key i.
fn assert_groups_match_keys(part: &mut TestPart, label: &str) {
    let body = only_body(part);
    let keys = body.face_keys.expect("faceKeys");
    assert_eq!(i64::try_from(keys.len()).unwrap(), body.faces, "{label}");
    let client = part.client();
    let args = CalculateFacetsArgs {
        tolerance: 0.01,
        ..Default::default()
    };
    let whole = groups(&client.body().calculate_facets(&args).expect("body facets"));
    assert_eq!(whole.len(), keys.len(), "{label}");
    for (index, (group, face_key)) in whole.iter().zip(keys).enumerate() {
        let args = FaceFacetsArgs {
            body_index: 0,
            face_key,
            tolerance: 0.01,
        };
        let face = groups(
            &client
                .body()
                .face_calculate_facets(&args)
                .expect("face facets"),
        );
        let (one, all) = (area_vector(&face[0]), area_vector(group));
        let same_side = one.iter().zip(all).all(|(a, b)| (a - b).abs() < 1e-6);
        assert!(same_side, "{label} face {index}: {one:?}, expected {all:?}");
        let (one, all) = (signed_volume(&face[0]), signed_volume(group));
        assert!(
            (one - all).abs() < 1e-6,
            "{label} face {index}: {one}, expected {all}"
        );
    }
}

#[test]
fn facet_group_i_belongs_to_face_key_i() {
    let mut ring = part_mm();
    extrude_circles(&mut ring, "xy", &[10.0, 4.0]);
    assert_groups_match_keys(&mut ring, "ring");

    let mut combined = part_mm();
    add_rect_body_mm(&mut combined, [0.0, 0.0, 20.0, 10.0], 10.0);
    add_rect_body_mm(&mut combined, [15.0, 0.0, 40.0, 6.0], 10.0);
    let args = json!({"targetIndex": 0, "toolIndices": [1], "operation": "join"});
    add_feature(&mut combined, "combine", args);
    assert_groups_match_keys(&mut combined, "combine");
}

/// A normal at the middle of each face, and the point just outside the solid along it.
#[test]
fn the_normal_of_each_face_points_out_of_the_solid() {
    for plane in ["xy", "yz"] {
        let mut part = part_mm();
        extrude_circles(&mut part, plane, &[10.0, 4.0]);
        let body = only_body(&mut part);
        for face_key in body.face_keys.unwrap() {
            let args = FaceEvaluateArgs {
                face_key,
                mode: "normalAtParam".into(),
                ..Default::default()
            };
            let client = part.client();
            let result = client.body().face_evaluate(&args).expect("evaluate");
            let (point, normal) = (result.points.unwrap(), result.normals.unwrap());
            let side = ring_side(plane, &point, &normal);
            assert!(side > 0.0, "{plane}: normal {normal:?} at {point:?}");
        }
    }
}

/// Positive when `normal` leaves the ring at `point`; the ring is 6 mm high (0.6 cm).
fn ring_side(plane: &str, point: &[f64], normal: &[f64]) -> f64 {
    let (axis, across) = if plane == "xy" {
        (2, [0, 1])
    } else {
        (0, [1, 2])
    };
    if normal[axis].abs() > 0.5 {
        return normal[axis] * (point[axis] - 0.3);
    }
    let radius = across
        .iter()
        .map(|i| point[*i] * point[*i])
        .sum::<f64>()
        .sqrt();
    let outward: f64 = across.iter().map(|i| point[*i] * normal[*i]).sum();
    outward * (radius - 0.7)
}

#[test]
fn a_blend_on_a_solid_leaves_a_solid() {
    // The volume of a cylinder (r = 5 mm, h = 6 mm) less the volume that the blend removes.
    let cases = [
        ("chamfer", "distance", 467.443),
        ("fillet", "radius", 469.591),
    ];
    for (kind, size, volume) in cases {
        let mut part = part_mm();
        extrude_circles(&mut part, "xy", &[5.0]);
        let edge = only_body(&mut part).edge_keys.expect("edgeKeys");
        let circle = circular_edge(&mut part, &edge);
        add_feature(
            &mut part,
            kind,
            json!({size: "0.5 mm", "edgeRefs": [circle]}),
        );
        let body = only_body(&mut part);
        assert!(body.solid, "{kind}");
        assert_eq!((body.kind.as_str(), body.faces), ("solid", 4), "{kind}");
        assert_close(part.body_volumes_mm3()[0], volume, kind);
    }
}

fn circular_edge(part: &mut TestPart, keys: &[String]) -> String {
    let host = part.host();
    let is_circle = |key: &&String| {
        let args = json!({"bodyIndex": 0, "edgeKey": key});
        let read = call(&host, "body.edgeGeometry", args);
        read["curve"]["kind"] == "arc"
    };
    keys.iter()
        .find(is_circle)
        .expect("a circular edge")
        .clone()
}

/// The part option `chamferFlatCorners` tells what the kernel does at such a corner (#4394).
#[test]
fn three_chamfers_that_meet_leave_a_flat_corner() {
    let mut part = part_mm();
    add_rect_body_mm(&mut part, [0.0, 0.0, 10.0, 10.0], 5.0);
    let keys = only_body(&mut part).edge_keys.expect("edgeKeys");
    let host = part.host();
    let at_corner = |key: &&String| {
        let args = json!({"bodyIndex": 0, "edgeKey": key});
        let read = call(&host, "body.edgeGeometry", args);
        let ends: Vec<f64> = serde_json::from_value(read["curve"]["points"].clone()).unwrap();
        ends.chunks(3)
            .any(|end| end.iter().all(|value| value.abs() < 1.0e-9))
    };
    let edges: Vec<_> = keys.iter().filter(at_corner).collect();
    assert_eq!(edges.len(), 3);
    let args = json!({"distance": "1 mm", "edgeRefs": edges});
    add_feature(&mut part, "chamfer", args);
    let body = only_body(&mut part);
    // Six sides, three chamfers, and the flat corner.
    assert_eq!((body.solid, body.faces), (true, 10));
}

/// The desktop reads the rows after each call, so they do not carry a key for each entity (#4410).
#[test]
fn the_desktop_rows_are_the_listed_bodies_without_entity_keys() {
    let mut part = part_mm();
    add_rect_body_mm(&mut part, [0.0, 0.0, 10.0, 10.0], 5.0);
    let mut listed = only_body(&mut part);
    assert!(listed.face_keys.is_some() && listed.edge_keys.is_some());
    let document = part.document();
    let rows = part.workspace.part_body_rows(document).expect("rows");
    (listed.face_keys, listed.edge_keys) = (None, None);
    assert_eq!(json!(rows), json!([listed]));
}
