// SPDX-License-Identifier: GPL-2.0-only
//! Black-box regression for issue #4211: 50 consecutive cuts on one cylinder must keep every
//! feature healthy, preserve the z=0 planar base face reference key, and keep encoded reference
//! keys bounded below MAX_DERIVED_BYTES.

use super::{
    add_circle_mm, add_feature, assert_model_healthy, create_part_doc, create_xy_sketch,
    spawn_live_desktop,
};
use oblikovati_api::{
    client::Client,
    wire::{BodyFaceGeometryArgs, BodyTopology, TopologyRef},
};
use oblikovati_bdd::WireCaller;
use serde_json::json;

const CUT_COUNT: usize = 50;
const MAX_DERIVED_BYTES: usize = 16_384;

pub(crate) fn run() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    create_part_doc(&client, "LongFeatureHistoryFiftyCuts");
    author_base_cylinder(&client);
    let (after_2, after_9, after_50) = apply_fifty_grid_cuts(&client);
    assert_stable_base_face_key(&after_2, &after_9, &after_50);
    assert_bounded_reference_keys(&client);
    assert_feature_count_and_health(&client);
}

fn author_base_cylinder(client: &Client<&WireCaller>) {
    let base_sk = create_xy_sketch(client);
    add_circle_mm(client, base_sk, [0.0, 0.0], "40 mm");
    add_feature(
        client,
        "extrude",
        json!({ "sketchIndex": base_sk, "profileIndex": 0, "distance": "10 mm", "operation": "new" }),
    );
}

fn apply_fifty_grid_cuts(client: &Client<&WireCaller>) -> (String, String, String) {
    let mut base_after_2 = String::new();
    let mut base_after_9 = String::new();
    for k in 0..CUT_COUNT {
        apply_single_grid_cut(client, k);
        if k + 1 == 2 {
            base_after_2 = planar_base_face_key(client);
        } else if k + 1 == 9 {
            base_after_9 = planar_base_face_key(client);
        }
    }
    (base_after_2, base_after_9, planar_base_face_key(client))
}

fn apply_single_grid_cut(client: &Client<&WireCaller>, k: usize) {
    let cx_mm = ((k % 10) as f64 - 4.5) * 5.0;
    let cy_mm = ((k / 10) as f64 - 2.0) * 5.0;
    let sk = create_xy_sketch(client);
    add_circle_mm(client, sk, [cx_mm, cy_mm], "1 mm");
    add_feature(
        client,
        "extrude",
        json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "distance": "5 mm",
            "operation": "cut",
            "direction": "positive",
        }),
    );
}

fn planar_base_face_key(client: &Client<&WireCaller>) -> String {
    let bodies = reference_bodies(client);
    assert_eq!(bodies.len(), 1, "expected single cut solid body");
    let faces = bodies[0].faces.as_deref().expect("expected face keys");
    faces
        .iter()
        .find(|f| is_z_zero_plane_face(client, f))
        .expect("expected z=0 planar base face")
        .key
        .clone()
}

fn is_z_zero_plane_face(client: &Client<&WireCaller>, face: &TopologyRef) -> bool {
    if face.kind == "plane"
        && let Some(pt) = face.point.as_deref()
    {
        return pt.get(2).is_some_and(|z| z.abs() < 1e-3);
    }
    let args = BodyFaceGeometryArgs {
        body_index: 0,
        face_key: face.key.clone(),
        ..Default::default()
    };
    let s = client.body().face_geometry(&args).expect("face").surface;
    s.kind == "plane"
        && s.origin
            .as_deref()
            .and_then(|o| o.get(2))
            .is_some_and(|z| z.abs() < 1e-3)
}

fn assert_stable_base_face_key(after_2: &str, after_9: &str, after_50: &str) {
    assert!(!after_2.is_empty(), "expected non-empty base face key");
    assert_eq!(after_2, after_9, "base face key drifted after 9th cut");
    assert_eq!(after_2, after_50, "base face key drifted after 50th cut");
}

fn assert_bounded_reference_keys(client: &Client<&WireCaller>) {
    let mut max_bytes = 0usize;
    for body in &reference_bodies(client) {
        max_bytes = max_bytes
            .max(max_hex_bytes(body.faces.as_deref().unwrap_or_default()))
            .max(max_hex_bytes(body.edges.as_deref().unwrap_or_default()))
            .max(max_hex_bytes(body.vertices.as_deref().unwrap_or_default()));
    }
    assert!(
        max_bytes > 0 && max_bytes < MAX_DERIVED_BYTES,
        "expected 0 < max_bytes < {MAX_DERIVED_BYTES}, got {max_bytes}"
    );
}

fn max_hex_bytes(refs: &[TopologyRef]) -> usize {
    let mut max_b = 0usize;
    for r in refs {
        assert_eq!(r.key.len() % 2, 0, "expected even-length hex key");
        max_b = max_b.max(r.key.len() / 2);
    }
    max_b
}

fn reference_bodies(client: &Client<&WireCaller>) -> Vec<BodyTopology> {
    client
        .model()
        .reference_keys()
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default()
}

fn assert_feature_count_and_health(client: &Client<&WireCaller>) {
    let tree = client.model().tree().expect("model.tree");
    let count = tree.features.unwrap_or_default().len();
    assert_eq!(count, CUT_COUNT + 1, "expected base cylinder + 50 cuts");
    assert_model_healthy(client);
}
