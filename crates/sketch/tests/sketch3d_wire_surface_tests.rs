// SPDX-License-Identifier: GPL-2.0-only
//! Focused wire tests for 3D sketch silhouette host-body context, plane-ref validation,
//! `onFace` constraint persistence, and include-ref resolution.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::*;
use oblikovati_sketch::Sketch3D;
use serde_json::json;
use std::rc::Rc;

mod common;
use common::WireFixture;

type OutlinePart = (Option<[[f64; 3]; 2]>, Vec<[f64; 3]>);
type TestBody = (
    String,
    Vec<Vec<u8>>,
    Rc<dyn Fn([f64; 3]) -> Result<Vec<OutlinePart>, String>>,
);
type TestSegment = (Vec<String>, [[f64; 3]; 2]);

/// A part with one empty 3D sketch.
fn fixture_with_sketch() -> WireFixture {
    let mut fx = WireFixture::new();
    let _ = fx.cmd(METHOD_SKETCH3_D_CREATE, json!({}));
    fx
}

/// The faces of a 2 x 2 x 1 box named `BoxBody`, and one line of its outline.
fn box_body() -> Vec<TestBody> {
    let faces = vec![b"top".to_vec(), b"side".to_vec()];
    let outline = |_| Ok(vec![(None, vec![[0.0, 0.0, 1.0], [2.0, 0.0, 1.0]])]);
    vec![("BoxBody".into(), faces, Rc::new(outline))]
}

fn silhouette_request() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "sketchIndex": 0, "kind": "silhouette", "faceRefs": ["BoxBody"], "viewDir": [0.0, 0.0, 1.0]
    }))
    .expect("encode")
}

/// Dispatch `method` with evaluated bodies and include segments as the host context.
fn host_cmd(
    fx: &mut WireFixture,
    (bodies, segments): (&[TestBody], &[TestSegment]),
    method: &str,
    raw: &[u8],
) -> Result<serde_json::Value, oblikovati_api::Error> {
    let context = (bodies, &[][..], &[][..], segments, &[][..]);
    let reply = Sketch3D::dispatch_wire_command_with_host(
        &mut fx.sketches,
        &fx.params,
        &mut fx.ids,
        context,
        method,
        raw,
    )?;
    Ok(serde_json::from_slice(&reply).expect("decode"))
}

/// Dispatch `method` with no host context, returning the wire error.
fn bare_cmd_err(fx: &mut WireFixture, method: &str, raw: &[u8]) -> oblikovati_api::Error {
    Sketch3D::dispatch_wire_command(&mut fx.sketches, &fx.params, &mut fx.ids, method, raw)
        .expect_err("expected the wire command to be refused")
}

#[test]
fn sketch3d_silhouette_uses_the_host_body() {
    let mut fx = fixture_with_sketch();
    let bodies = box_body();
    let reply = host_cmd(
        &mut fx,
        (&bodies, &[]),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &silhouette_request(),
    )
    .expect("silhouette with evaluated body");
    assert_eq!(reply["healthy"], true);
    let curves = fx.sketches.spatial_sketches()[0].silhouette_curves();
    assert_eq!(curves[0].body_name, "BoxBody");
}

#[test]
fn sketch3d_silhouette_declines_a_missing_body() {
    let mut fx = fixture_with_sketch();
    let err = bare_cmd_err(
        &mut fx,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &silhouette_request(),
    );
    assert!(err.0.contains("BoxBody"), "{err:?}");
}

#[test]
fn sketch3d_on_face_curve_declines_an_unknown_plane_ref() {
    let mut fx = fixture_with_sketch();
    let bad_plane = serde_json::to_vec(&json!({
        "sketchIndex": 0, "kind": "onFace", "faceRefs": ["WorkPlaneMissing"], "uv": [0.0, 0.0, 1.0, 1.0]
    }))
    .expect("encode");
    let err = bare_cmd_err(&mut fx, METHOD_SKETCH3_D_ADD_SURFACE_CURVE, &bad_plane);
    assert!(err.0.contains("WorkPlaneMissing"), "{err:?}");
}

#[test]
fn sketch3d_on_face_constraint_persists_on_the_point() {
    let mut fx = fixture_with_sketch();
    let pt = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": 0, "kind": "point", "points": [[1.0, 2.0, 3.0]]}),
    );
    let pt_id = pt["entityId"].as_u64().expect("pt");
    let on_face = fx.cmd(
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({"sketchIndex": 0, "kind": "onFace", "entities": [pt_id], "faceRef": "xy"}),
    );
    assert_eq!(on_face["kind"], "onFace");
    assert_eq!(
        fx.sketches.spatial_sketches()[0]
            .on_face_constraints()
            .len(),
        1
    );
}

/// Regression (PR #4371 review): `edge:N`/`vertex:N` include refs were also parsed as
/// ordinals into the body face-segment list, a different list from the one the host minted
/// those aliases for. Only host-minted aliases resolve now.
#[test]
fn sketch3d_include_resolves_only_host_minted_edge_and_vertex_aliases() {
    let mut fx = fixture_with_sketch();
    let bodies = box_body();
    let segments = vec![(
        vec!["edge:0".to_owned()],
        [[0.0, 5.0, 0.0], [1.0, 5.0, 0.0]],
    )];
    let unaliased = include_reply(&mut fx, (&bodies, &[]), "vertex:1");
    assert_eq!(unaliased["healthy"], json!(false), "{unaliased}");
    let aliased = include_reply(&mut fx, (&bodies, &segments), "edge:0");
    assert_eq!(aliased["healthy"], json!(true), "{aliased}");
    assert_eq!(aliased["created"].as_array().map(Vec::len), Some(1));
}

fn include_reply(
    fx: &mut WireFixture,
    context: (&[TestBody], &[TestSegment]),
    reference: &str,
) -> serde_json::Value {
    let raw = serde_json::to_vec(&json!({"sketchIndex": 0, "refs": [reference]})).expect("encode");
    host_cmd(fx, context, METHOD_SKETCH3_D_INCLUDE, &raw)
        .unwrap_or_else(|e| panic!("sketch3d.include({reference:?}) failed: {e}"))
}

#[test]
fn sketch3d_intersection_pairs_all_first_and_second_set_refs() {
    let mut fx = fixture_with_sketch();
    let reply = fx.cmd(
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({"sketchIndex": 0, "kind": "intersection", "faceRefs": ["xy", "xz"], "workRefs": ["yz"]}),
    );
    assert_eq!(reply["healthy"], true);
    assert_eq!(
        fx.sketches.spatial_sketches()[0]
            .intersection_curves()
            .len(),
        2
    );
}

#[test]
fn sketch3d_silhouette_checks_all_face_refs_for_named_body() {
    let mut fx = fixture_with_sketch();
    let mut bodies = box_body();
    let (_, faces, outline) = bodies[0].clone();
    bodies.push(("SecondBody".into(), faces, outline));
    let body = json!({
        "sketchIndex": 0, "kind": "silhouette",
        "faceRefs": ["face:0", "SecondBody"], "viewDir": [0.0, 0.0, 1.0]
    });
    let req = serde_json::to_vec(&body).expect("encode");
    let m = METHOD_SKETCH3_D_ADD_SURFACE_CURVE;
    let reply = host_cmd(&mut fx, (&bodies, &[]), m, &req).expect("multi-ref");
    assert_eq!(reply["healthy"], true);
    let curves = fx.sketches.spatial_sketches()[0].silhouette_curves();
    let names: Vec<&str> = curves.iter().map(|c| c.body_name.as_str()).collect();
    assert_eq!(names, vec!["BoxBody", "SecondBody"]);
}
