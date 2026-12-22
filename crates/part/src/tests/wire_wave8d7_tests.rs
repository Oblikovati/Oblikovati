// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-7 unit tests for body/face queries, transient B-Rep extensions, planar wire offset,
//! analysis queries, and surface continuity / world-to-UV projection on [`PartFeatureSlice`].

use crate::{
    PartDocument, PartEvaluationService, PartFeatureSlice,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::{Document, DocumentId};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

fn call_part<Req: Serialize, Resp: DeserializeOwned>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &Req,
) -> Resp {
    let raw = serde_json::to_string(req).unwrap();
    let out = PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{method} decode failed: {e} ({out})"))
}

fn make_box_part() -> (PartDocument, PartEvaluationService) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Wave8D7Box");
    let mut eval = PartEvaluationService::new();
    let mut geom = Sketch2D::default();
    let pts = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
    let mut pids = Vec::new();
    for p in pts {
        let id = SketchEntityId(doc.base_mut().reservations_mut().allocate().unwrap());
        geom.add_point(id, p).unwrap();
        pids.push(id);
    }
    for i in 0..4 {
        let lid = SketchEntityId(doc.base_mut().reservations_mut().allocate().unwrap());
        geom.add_line(lid, [pids[i], pids[(i + 1) % 4]]).unwrap();
    }
    let sk = doc.add_sketch("Sketch1", SketchPlane::xy(), geom).unwrap();
    let _: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "extrude",
            "args": { "sketchIndex": sk.0, "distance": "1 cm" }
        }),
    );
    (doc, eval)
}

#[test]
fn wave8d7_body_and_face_queries_round_trip() {
    let (mut doc, mut eval) = make_box_part();

    let rb: BodyRangeBoxResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_RANGE_BOX,
        &json!({ "bodyIndex": 0, "precise": true, "oriented": false }),
    );
    assert!(rb.min.is_some() && rb.max.is_some());

    let inside: IsPointInsideResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_IS_POINT_INSIDE,
        &json!({ "bodyIndex": 0, "point": [1.0, 0.5, 0.5], "onTolerance": 1e-6 }),
    );
    assert_eq!(inside.containment, "inside");

    let val: ValidateBodyResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_VALIDATE,
        &json!({ "bodyIndex": 0, "checkLevel": 1 }),
    );
    assert!(val.valid);

    let facets: FacetSetResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_CALCULATE_FACETS,
        &json!({ "bodyIndex": 0, "tolerance": 0.05, "includeTextureMap": false }),
    );
    assert!(facets.facet_count > 0);
    let cached_f: FacetSetResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_EXISTING_FACETS,
        &json!({ "bodyIndex": 0, "tolerance": 0.05, "includeTextureMap": true }),
    );
    assert_eq!(cached_f.facet_count, facets.facet_count);
    let ftols: FacetTolerancesResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_FACET_TOLERANCES,
        &json!({ "bodyIndex": 0 }),
    );
    assert_eq!(ftols.tolerances.unwrap(), vec![0.05]);

    let strokes: StrokeSetResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_CALCULATE_STROKES,
        &json!({ "bodyIndex": 0, "tolerance": 0.05 }),
    );
    assert!(strokes.vertex_count > 0);
    let cached_s: StrokeSetResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_EXISTING_STROKES,
        &json!({ "bodyIndex": 0, "tolerance": 0.05 }),
    );
    assert_eq!(cached_s.vertex_count, strokes.vertex_count);
    let stols: FacetTolerancesResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_STROKE_TOLERANCES,
        &json!({ "bodyIndex": 0 }),
    );
    assert_eq!(stols.tolerances.unwrap(), vec![0.05]);

    let shells: BodyShellsResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_SHELLS,
        &json!({ "bodyIndex": 0 }),
    );
    assert_eq!(shells.shells.unwrap().len(), 1);
    let wires: BodyWiresResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_WIRES,
        &json!({ "bodyIndex": 0 }),
    );
    let _ = wires;

    let conv: ConvexityEdgesResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_CONVEXITY_EDGES,
        &json!({ "bodyIndex": 0, "collection": "allConvex" }),
    );
    assert!(!conv.edges.unwrap_or_default().is_empty());

    let bound: BindTransientKeyResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_BIND_TRANSIENT_KEY,
        &json!({ "bodyIndex": 0, "transientKey": 1 }),
    );
    assert!(bound.found && !bound.key.is_empty());

    let ray: FindUsingRayResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_FIND_USING_RAY,
        &json!({ "bodyIndex": 0, "origin": [1.0, 0.5, 5.0], "direction": [0.0, 0.0, -1.0], "radius": 0.0, "findFirstOnly": true }),
    );
    assert!(!ray.hits.unwrap_or_default().is_empty());

    let keys: ReferenceKeysResult =
        call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, &json!({}));
    let edge_key = keys.bodies.unwrap()[0].edges.as_ref().unwrap()[0]
        .key
        .clone();
    let egeom: BodyEdgeGeometryResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_EDGE_GEOMETRY,
        &json!({ "bodyIndex": 0, "edgeKey": edge_key, "asNurbs": false }),
    );
    assert!(!egeom.curve.kind.is_empty());

    let renamed: BodyInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_RENAME,
        &json!({ "bodyIndex": 0, "name": "Housing" }),
    );
    assert_eq!(renamed.name, "Housing");
    let hidden: BodyInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_BODY_SET_VISIBLE,
        &json!({ "bodyIndex": 0, "visible": false }),
    );
    assert!(!hidden.visible);

    let rkeys: ReferenceKeysResult =
        call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, &json!({}));
    let face_key = rkeys.bodies.unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let ffac: FacetSetResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FACE_CALCULATE_FACETS,
        &json!({ "bodyIndex": 0, "faceKey": face_key, "tolerance": 0.05 }),
    );
    assert!(ffac.facet_count > 0);
    let fstr: StrokeSetResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FACE_CALCULATE_STROKES,
        &json!({ "bodyIndex": 0, "faceKey": face_key, "tolerance": 0.05 }),
    );
    assert!(fstr.vertex_count > 0);
}

#[test]
fn wave8d7_brep_analysis_and_surface_queries_round_trip() {
    let (mut doc, mut eval) = make_box_part();

    let h1: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_COPY,
        &json!({ "source": { "bodyIndex": 0 } }),
    );
    let h2: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_COPY,
        &json!({ "source": { "handle": h1.handle } }),
    );
    let ident: BrepIdenticalBodiesResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_IDENTICAL_BODIES,
        &json!({ "sources": [{ "handle": h1.handle }, { "handle": h2.handle }], "tolerance": 1e-4 }),
    );
    assert!(!ident.groups.unwrap_or_default().is_empty());

    let _: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_TRANSFORM,
        &json!({
            "handle": h2.handle,
            "matrix": [1.0, 0.0, 0.0, 0.5,  0.0, 1.0, 0.0, 0.0,  0.0, 0.0, 1.0, 0.0,  0.0, 0.0, 0.0, 1.0]
        }),
    );
    let _: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_BOOLEAN,
        &json!({ "blankHandle": h1.handle, "tool": { "handle": h2.handle }, "operation": "union" }),
    );
    let h3: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_COPY,
        &json!({ "source": { "bodyIndex": 0 } }),
    );
    let sec: BrepWiresResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_SECTION_WITH_PLANE,
        &json!({ "source": { "handle": h3.handle }, "planeOrigin": [0.0, 0.0, 0.5], "planeNormal": [0.0, 0.0, 1.0] }),
    );
    assert!(sec.handle > 0);
    let sec2: BrepWiresResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_SECTION_WITH_PLANE,
        &json!({ "source": { "handle": h3.handle }, "planeOrigin": [0.0, 0.0, 0.8], "planeNormal": [0.0, 0.0, 1.0] }),
    );
    let ruled: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_RULED_SURFACE,
        &json!({
            "sectionOne": { "body": { "handle": sec.handle }, "wireIndex": 0 },
            "sectionTwo": { "body": { "handle": sec2.handle }, "wireIndex": 0 }
        }),
    );
    assert!(ruled.handle > 0);
    let woff: OffsetPlanarWireResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_WIRE_OFFSET_PLANAR,
        &json!({ "handle": sec.handle, "wireIndex": 0, "distance": 0.1, "normal": [0.0, 0.0, 1.0], "cornerClosure": "miter" }),
    );
    assert!(woff.handle > 0);

    let desc: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_DESCRIBE,
        &json!({ "handle": h3.handle }),
    );
    assert_eq!(desc.handle, h3.handle);
    let fkey = "face:0".to_owned();
    let _: BrepWiresResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_SILHOUETTE,
        &json!({ "source": { "handle": h3.handle }, "faceKey": fkey, "viewDirection": [0.0, 0.0, 1.0], "includeBoundary": true }),
    );
    let _: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_OFFSET_FACES,
        &json!({ "source": { "handle": h3.handle }, "faceKeys": [fkey], "distance": 0.1 }),
    );
    let _: BrepImprintResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_IMPRINT,
        &json!({ "bodyOne": { "handle": h1.handle }, "bodyTwo": { "handle": h2.handle } }),
    );
    let _: BrepHandleResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_DELETE_FACES,
        &json!({ "handle": h3.handle, "faceKeys": [fkey], "keepInstead": false }),
    );
    let to_def: BrepToDefinitionResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_BREP_TO_DEFINITION,
        &json!({ "bodyIndex": 0, "asNurbs": false }),
    );
    assert!(to_def.definition.solid);

    let health: ModelHealthResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_ANALYSIS_MODEL_HEALTH,
        &json!({}),
    );
    assert_eq!(health.overall, "ok");

    let rkeys: ReferenceKeysResult =
        call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, &json!({}));
    let b0 = &rkeys.bodies.unwrap()[0];
    let fk = b0.faces.as_ref().unwrap()[0].key.clone();
    let ek = b0.edges.as_ref().unwrap()[0].key.clone();
    let area: MeasureResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_ANALYSIS_MEASURE,
        &json!({ "type": "area", "bodyIndex": 0, "keyA": fk }),
    );
    assert!(area.value > 0.0 && area.unit == "mm²");
    let len: MeasureResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_ANALYSIS_MEASURE,
        &json!({ "type": "length", "bodyIndex": 0, "keyA": ek }),
    );
    assert!(len.value > 0.0 && len.unit == "mm");

    let cont: AnalysisContinuityResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_ANALYSIS_CONTINUITY,
        &json!({
            "a": { "bodyIndex": 0, "edgeKey": ek },
            "b": { "bodyIndex": 0, "edgeKey": ek },
            "samples": 5
        }),
    );
    // Both sides are the same box edge, thus the two faces meet in position but not in tangency.
    assert!(cont.pass_g0 && !cont.pass_g1);

    let p1 = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: vec![
            NurbsCurve3D::line([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
            NurbsCurve3D::line([0.0, 2.0, 0.0], [2.0, 2.0, 0.0]),
        ],
        options: None,
    })
    .unwrap();
    let p2 = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: vec![
            NurbsCurve3D::line([2.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
            NurbsCurve3D::line([2.0, 2.0, 0.0], [4.0, 2.0, 0.0]),
        ],
        options: None,
    })
    .unwrap();
    doc.append_feature("PatchA", PartFeatureDefinition::Surfacing(Box::new(p1)))
        .unwrap();
    doc.append_feature("PatchB", PartFeatureDefinition::Surfacing(Box::new(p2)))
        .unwrap();
    let sc: serde_json::Value = call_part(
        &mut doc,
        &mut eval,
        "surface.continuity",
        &json!({ "bodyA": "PatchA", "edgeA": "uMax", "bodyB": "PatchB", "edgeB": "uMin", "samples": 5 }),
    );
    assert_eq!(sc["g0"].as_bool(), Some(true));
    let uv: serde_json::Value = call_part(
        &mut doc,
        &mut eval,
        "surface.worldToUv",
        &json!({ "body": "PatchA", "point": [1.0, 1.0, 0.0] }),
    );
    assert!(uv["distance"].as_f64().unwrap() < 1e-6);
}
