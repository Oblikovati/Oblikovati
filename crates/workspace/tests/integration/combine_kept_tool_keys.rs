// SPDX-License-Identifier: GPL-2.0-only
//! A combine that keeps its tools gives each entity of the part its own reference key (#4414).
use crate::{
    combine_and_thin_feature::{add_rect_body_mm, assert_close},
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyInfo, ConvexityEdgesArgs, FaceFacetsArgs, METHOD_FEATURES_ADD},
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Two overlapping boxes; the second box is the target and the first box is the tool.
fn combined_part(operation: &str, keep_tools: bool) -> TestPart {
    let mut part = part_mm();
    add_rect_body_mm(&mut part, [0.0, 0.0, 20.0, 10.0], 10.0);
    add_rect_body_mm(&mut part, [15.0, 0.0, 40.0, 6.0], 10.0);
    let args = json!({
        "targetIndex": 1, "toolIndices": [0], "operation": operation, "keepToolBodies": keep_tools
    });
    add_feature(&mut part, "combine", args);
    part
}

fn add_feature(part: &mut TestPart, kind: &str, args: Value) {
    let payload = json!({"kind": kind, "args": args});
    let added = call(&part.host(), METHOD_FEATURES_ADD, payload);
    assert_eq!(
        added["health"].as_str().unwrap_or(""),
        "",
        "{kind}: {added}"
    );
}

fn bodies(part: &mut TestPart) -> Vec<BodyInfo> {
    let listed = part.client().body().list(&EmptyObject {});
    listed.expect("body.list").bodies.unwrap_or_default()
}

fn keys_of(body: &BodyInfo) -> BTreeSet<&String> {
    let faces = body.face_keys.iter().flatten();
    faces.chain(body.edge_keys.iter().flatten()).collect()
}

/// The key of the convex edge with its middle at `point`, in centimetres.
fn edge_at(part: &mut TestPart, body_index: i64, point: [f64; 3]) -> String {
    let args = ConvexityEdgesArgs {
        body_index,
        collection: "allConvex".into(),
    };
    let edges = part.client().body().convexity_edges(&args);
    let edges = edges.expect("convex edges").edges.unwrap();
    let found = edges.iter().find(|edge| {
        let middle = edge.point.as_ref().unwrap();
        middle.iter().zip(point).all(|(a, b)| (a - b).abs() < 1e-6)
    });
    found.expect("an edge at the point").key.clone()
}

/// The key of the face that is in the plane x = 0.
fn face_at_x0(part: &mut TestPart, body: &BodyInfo) -> String {
    let client = part.client();
    let on_plane = |key: &&String| {
        let args = FaceFacetsArgs {
            body_index: body.index,
            face_key: (*key).clone(),
            tolerance: 0.01,
        };
        let facets = client.body().face_calculate_facets(&args).expect("facets");
        let points = facets.vertex_coordinates.unwrap();
        points.as_chunks::<3>().0.iter().all(|p| p[0].abs() < 1e-6)
    };
    let mut keys = body.face_keys.iter().flatten();
    keys.find(on_plane).expect("a face at x = 0").clone()
}

#[test]
fn a_combine_with_kept_tools_gives_no_key_to_two_bodies() {
    for operation in ["join", "cut", "intersect"] {
        let mut part = combined_part(operation, true);
        let bodies = bodies(&mut part);
        assert_eq!(bodies.len(), 2, "{operation}");
        let tool = keys_of(&bodies[0]);
        let shared: Vec<_> = tool.intersection(&keys_of(&bodies[1])).copied().collect();
        assert!(shared.is_empty(), "{operation}: shared keys {shared:?}");
    }
}

#[test]
fn a_fillet_a_chamfer_and_a_hole_change_only_the_combined_body() {
    // The left end of the combined body comes from the tool; the kept tool has the same geometry.
    let cases = [
        ("fillet", (1.0 - std::f64::consts::FRAC_PI_4) * 10.0),
        ("chamfer", 0.5 * 10.0),
        ("hole", std::f64::consts::PI * 4.0),
    ];
    for (kind, removed) in cases {
        let mut part = combined_part("join", true);
        let before = part.body_volumes_mm3();
        let combined = usize::from(before[1] > before[0]);
        let body = bodies(&mut part).remove(combined);
        let edge = edge_at(&mut part, body.index, [0.0, 0.0, 0.5]);
        let args = match kind {
            "fillet" => json!({"radius": "1 mm", "edgeRefs": [edge]}),
            "chamfer" => json!({"distance": "1 mm", "edgeRefs": [edge]}),
            _ => {
                let face = face_at_x0(&mut part, &body);
                json!({"faceRef": face, "diameter": "2 mm", "depth": "4 mm"})
            }
        };
        add_feature(&mut part, kind, args);
        let after = part.body_volumes_mm3();
        assert_close(after[combined], before[combined] - removed, kind);
        assert_close(after[1 - combined], 2000.0, "kept tool");
    }
}

#[test]
fn a_combine_that_consumes_its_tools_keeps_their_keys() {
    let mut part = part_mm();
    add_rect_body_mm(&mut part, [0.0, 0.0, 20.0, 10.0], 10.0);
    let tool = bodies(&mut part).remove(0);
    let tool_face = face_at_x0(&mut part, &tool);
    let mut part = combined_part("join", false);
    let bodies = bodies(&mut part);
    assert_eq!(bodies.len(), 1);
    assert_eq!(face_at_x0(&mut part, &bodies[0]), tool_face);
}
