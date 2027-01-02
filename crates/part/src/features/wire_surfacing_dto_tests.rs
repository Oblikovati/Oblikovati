// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests verifying canonical `oblikovati_api::wire::featureargs` DTO deserialization,
//! `#4254` explicit-zero rejection, `#4259` `axisOrigin` persistence, `#4250`/`#4258`
//! edit-point parametrization, fitSurface spans/degrees, mesh solid decoupling, and rejection of
//! uncontracted surfacing kind strings (#4347).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId, FeatureReadKey,
        part::PartFeatureDefinition,
        surfacing_feature::{
            MeshFeatureOptions, SurfacingFeatureDefinition, SurfacingGeometryRef,
            SurfacingOperation, inputs::resolve_surface_body_ref,
        },
    },
    features::{
        PartFeatureSlice,
        wire_surfacing::wire_add_cv_sculpt,
        wire_surfacing_align::{
            wire_add_align_surface, wire_add_fair_surface, wire_add_rebuild_surface,
        },
        wire_surfacing_curves::{
            wire_add_blend_curve, wire_add_cv_curve, wire_add_edit_point_curve,
        },
        wire_surfacing_deform::wire_add_deform,
        wire_surfacing_fill::{wire_add_fill_surface, wire_add_fit_surface},
        wire_surfacing_fillets::wire_add_surface_fillet,
        wire_surfacing_mesh::wire_add_mesh,
        wire_surfacing_network::wire_add_network_surface,
        wire_surfacing_subd::{wire_add_convert_to_base_feature, wire_add_freeform_box},
    },
    kernel::body_queries::hex_key,
    surfacing::NurbsCurve3D,
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT};
use oblikovati_foundation::{DocumentId, DomainError};
use serde_json::{Value, json};

const LEGACY_KINDS: &[&str] = &[
    "skin",
    "rail",
    "square",
    "surfacePrimitive",
    "freeformBlend",
    "flange",
    "trimSurface",
    "extendSurface",
    "subdSurface",
    "meshSmooth",
    "bendDeform",
];

fn new_doc() -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(921).unwrap(), "SurfacingDtoTests"),
        PartEvaluationService::new(),
    )
}

fn as_surf(def: &PartFeatureDefinition) -> &SurfacingFeatureDefinition {
    let PartFeatureDefinition::Surfacing(s) = def else {
        panic!("expected Surfacing");
    };
    s
}

fn edit_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: Value,
) -> Result<String, DomainError> {
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &req.to_string())
}

fn eval_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
) -> (String, String) {
    let ev = eval.evaluate(doc).unwrap();
    let (sc, g) = (ev.scope(), ev.document_guid());
    let (_, solid) = ev
        .evaluation()
        .ordered_body_slots()
        .find(|((id, _), _)| *id == fid)
        .unwrap();
    let bk = hex_key(solid.body_reference_key(sc, g).unwrap());
    let fk = solid
        .face_reference_keys(sc, g)
        .ok()
        .and_then(|v| v.first().map(|k| hex_key(k)))
        .unwrap_or_default();
    (bk, fk)
}

fn add_network_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    x0: f64,
    z0: f64,
) -> (FeatureId, String, String) {
    let row = |y: f64| -> Vec<[f64; 3]> { (0..4).map(|i| [x0 + 2.0 * i as f64, y, z0]).collect() };
    let p = json!({ "uCurves": [row(0.0), row(1.5), row(3.0), row(4.0)] });
    let (fname, def) = wire_add_network_surface(doc, eval, &p).unwrap();
    let fid = doc.append_feature(&fname, def).unwrap();
    let (bk, fk) = eval_keys(doc, eval, fid);
    (fid, bk, fk)
}

fn add_cv_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let p = json!({ "degree": 3, "points": pts });
    let (fname, def) = wire_add_cv_curve(doc, eval, &p).unwrap();
    let fid = doc.append_feature(&fname, def).unwrap();
    (fid, eval_keys(doc, eval, fid).0)
}

#[test]
fn deform_deserializes_canonical_axis_and_preserves_axis_origin() {
    let (mut doc, mut eval) = new_doc();
    let (fid, bk, _) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    for (axis_vec, expected_idx) in [
        (vec![1.0, 0.0, 0.0], 0u8),
        (vec![0.0, -2.0, 0.0], 1u8),
        (vec![0.0, 0.0, 1.0], 2u8),
        (vec![1.0, 2.0, 3.0, 0.0, 1.0, 0.0], 1u8),
    ] {
        let p = json!({"mode":"bend","targetFeatureId":fid.0,"targetBodyKey":bk,"axis":axis_vec,"axisOrigin":[2.0,1.0,0.5],"magnitude":"15","rangeMin":"0.1","rangeMax":"0.9","latticeCounts":[3,3,2]});
        let (_, def) = wire_add_deform(&mut doc, &mut eval, &p).unwrap();
        let s = as_surf(&def);
        let SurfacingOperation::DeformSurface {
            axis, axis_origin, ..
        } = s.operation()
        else {
            panic!("expected DeformSurface");
        };
        assert_eq!(
            (*axis, *axis_origin, s.in_place_target_feature_id()),
            (expected_idx, Some([2.0, 1.0, 0.5]), Some(fid))
        );
    }
    let bad = json!({"mode":"bend","targetFeatureId":fid.0,"targetBodyKey":bk,"axis":[1.0,1.0,0.0],"magnitude":"15","latticeCounts":[3,3,2]});
    let err = wire_add_deform(&mut doc, &mut eval, &bad)
        .unwrap_err()
        .to_string();
    assert!(err.contains("principal axis"), "{err}");
}

#[test]
fn cv_sculpt_deserializes_canonical_dto_with_falloff() {
    let (mut doc, mut eval) = new_doc();
    let (fid, _, fk) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    let p = json!({"targetFeatureId":fid.0,"targetFaceKey":fk,"frame":"uvn","deltas":[{"u":1,"v":1,"delta":[0.0,0.0,1.2]}],"falloff":{"radius":"5 cm","shape":"smooth"}});
    let (_, def) = wire_add_cv_sculpt(&mut doc, &mut eval, &p).unwrap();
    let s = as_surf(&def);
    assert_eq!(s.in_place_target_feature_id(), Some(fid));
    assert!(
        matches!(s.operation(), SurfacingOperation::CvSculpt { offsets, .. } if !offsets.is_empty())
    );
}

#[test]
fn curves_deserialize_canonical_cv_edit_point_and_blend_dtos() {
    let (mut doc, mut eval) = new_doc();
    let (fid_a, key_a) = add_cv_curve(
        &mut doc,
        &mut eval,
        (0..4).map(|i| [i as f64, (i % 2) as f64, 0.0]).collect(),
    );
    let (fid_b, key_b) = add_cv_curve(
        &mut doc,
        &mut eval,
        (6..10)
            .map(|i| [i as f64, 2.0 + (i % 2) as f64, 0.0])
            .collect(),
    );
    let ep = json!({"degree":3,"points":[[0.0,1.0,0.0],[2.0,1.5,0.3],[4.0,1.2,0.6],[6.0,1.0,0.0]]});
    assert!(matches!(
        wire_add_edit_point_curve(&mut doc, &mut eval, &ep)
            .unwrap()
            .1,
        PartFeatureDefinition::Surfacing(_)
    ));
    let blend = json!({"curveA":{"featureId":fid_a.0,"referenceKey":key_a},"curveB":{"featureId":fid_b.0,"referenceKey":key_b},"continuityA":"g2","continuityB":"g2","scaleA":"1.0","scaleB":"1.0"});
    let (_, blend_def) = wire_add_blend_curve(&mut doc, &mut eval, &blend).unwrap();
    assert_eq!(as_surf(&blend_def).input_refs().sketch_curve_refs.len(), 2);
}

#[test]
fn align_rebuild_fair_and_freeform_deserialize_canonical_dtos_and_reject_explicit_zeros() {
    let (mut doc, mut eval) = new_doc();
    let (fid_m, _, face_m) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    let (fid_s, _, face_s) = add_network_patch(&mut doc, &mut eval, 6.0, 0.2);
    let align = json!({"masterFeatureId":fid_m.0,"masterFaceKey":face_m,"masterEdgeKey":"uMax","slaveFeatureId":fid_s.0,"slaveFaceKey":face_s,"slaveEdgeKey":"uMin","continuity":"g2","modifyMode":"project","tangentScale":"1.0","curvatureScale":"1.0"});
    let (_, adef) = wire_add_align_surface(&mut doc, &mut eval, &align).unwrap();
    assert_eq!(as_surf(&adef).in_place_target_feature_id(), Some(fid_s));
    let rb = json!({"targetFeatureId":fid_s.0,"targetFaceKey":face_s,"degreeU":3,"degreeV":3,"spansU":2,"spansV":2,"maxDeviation":"0.5 mm"});
    wire_add_rebuild_surface(&mut doc, &mut eval, &rb).expect("canonical RebuildSurface");
    for (du, dv) in [(0, 3), (3, 0)] {
        let z = json!({"targetFeatureId":fid_s.0,"targetFaceKey":face_s,"degreeU":du,"degreeV":dv,"spansU":2,"spansV":2});
        assert!(
            wire_add_rebuild_surface(&mut doc, &mut eval, &z)
                .unwrap_err()
                .to_string()
                .contains("got 0")
        );
    }
    let fair = json!({"targetFeatureId":fid_s.0,"targetFaceKey":face_s,"smoothingFactor":"0.4","iterations":6,"lockBoundary":true,"smoothU":true,"smoothV":true,"edgeInfluence":"1.0"});
    wire_add_fair_surface(&mut doc, &mut eval, &fair).expect("canonical FairSurface");
    let zf = json!({"targetFeatureId":fid_s.0,"targetFaceKey":face_s,"smoothingFactor":"0.4","iterations":0});
    assert!(
        wire_add_fair_surface(&mut doc, &mut eval, &zf)
            .unwrap_err()
            .to_string()
            .contains("got 0")
    );
    let ff = json!({"sizeX":"4 cm","sizeY":"4 cm","sizeZ":"4 cm","level":2});
    wire_add_freeform_box(&mut doc, &mut eval, &ff).expect("canonical FreeformBox");
}

#[test]
fn surface_fillet_rejects_inline_spec_bypass_and_uncontracted_kinds_decline() {
    let (mut doc, mut eval) = new_doc();
    let err = wire_add_surface_fillet(&mut doc, &mut eval, &json!({ "spec": { "radius": 1.0 } }))
        .unwrap_err()
        .to_string();
    assert!(err.contains("setA"), "{err}");
    assert!(wire_add_surface_fillet(&mut doc, &mut eval, &json!({"radius":"1 cm"})).is_err());
    for legacy in LEGACY_KINDS {
        let req = json!({ "kind": legacy, "args": {} }).to_string();
        assert!(
            PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_ADD, &req)
                .is_err()
        );
    }
}

fn build_ep_curve(p: Value) -> Result<NurbsCurve3D, DomainError> {
    let (mut doc, mut eval) = new_doc();
    let (_, def) = wire_add_edit_point_curve(&mut doc, &mut eval, &p)?;
    let SurfacingOperation::Curve3D { curve, .. } = as_surf(&def).operation() else {
        panic!("expected Curve3D");
    };
    Ok(curve.clone())
}

fn ep_pts() -> Value {
    json!([
        [0.0, 0.0, 0.0],
        [0.5, 1.2, 0.0],
        [5.0, 1.6, 0.4],
        [6.0, 0.0, 0.0]
    ])
}

#[test]
fn edit_point_curve_honors_parametrization_modes_and_declines_unknown() {
    let make = |m: &str| build_ep_curve(json!({"degree":3,"points":ep_pts(),"parametrization":m}));
    let (uni, chd, cen) = (
        make("uniform").unwrap(),
        make("chord").unwrap(),
        make("centripetal").unwrap(),
    );
    assert_ne!(uni.knots, chd.knots);
    assert_ne!(chd.knots, cen.knots);
    assert_ne!(uni.control_points, chd.control_points);
    assert_ne!(chd.control_points, cen.control_points);
    let err = make("bogus").unwrap_err().to_string();
    assert!(err.contains("uniform, chord, or centripetal"), "{err}");
}

#[test]
fn edit_point_curve_applies_progressive_degree_weights_and_knots() {
    let p2 = json!({"degree":3,"points":[[0.0,0.0,0.0],[2.0,0.0,0.0]],"progressiveDegree":true});
    assert_eq!(build_ep_curve(p2).unwrap().degree, 1);
    let w = vec![1.0, 2.0, 1.5, 1.5, 2.0, 1.0];
    let k = vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0];
    let c = build_ep_curve(json!({"degree":3,"points":ep_pts(),"weights":w,"knots":k})).unwrap();
    assert_eq!((c.weights, c.knots), (Some(w), k));
    assert!(build_ep_curve(json!({"degree":3,"points":ep_pts(),"weights":[1.0]})).is_err());
    assert!(build_ep_curve(json!({"degree":3,"points":ep_pts(),"knots":[1.0,0.0]})).is_err());
}

fn sample_stl() -> String {
    let v = [
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [0.0, 4.0, 0.0],
        [0.0, 0.0, 4.0],
    ];
    let tris = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
    let mut s = String::from("solid tetra\n");
    for [i, j, k] in tris {
        let (a, b, c) = (v[i], v[j], v[k]);
        s.push_str(&format!(
            "facet normal 0 0 1\nouter loop\nvertex {} {} {}\nvertex {} {} {}\nvertex {} {} {}\nendloop\nendfacet\n",
            a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]
        ));
    }
    s + "endsolid tetra\n"
}

#[test]
fn fit_surface_persists_spans_and_supports_degrees_1_to_5() {
    let (mut doc, mut eval) = new_doc();
    let (f1, _, _) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    let name = doc.features().get(f1).unwrap().name().to_owned();
    let p = json!({"cloud": name, "degree": 4, "nu": 6, "nv": 7});
    let (fname, def) = wire_add_fit_surface(&mut doc, &mut eval, &p).unwrap();
    let want = Some(MeshFeatureOptions {
        solid: false,
        target_spans: Some([6, 7]),
    });
    assert_eq!(as_surf(&def).mesh_options(), want);
    let fid = doc.append_feature(&fname, def).unwrap();
    let e5 = json!({"id": fid.0, "scalars": [{"index": 0, "value": "5"}]});
    edit_wire(&mut doc, &mut eval, e5).unwrap();
    let after = as_surf(doc.features().get(fid).unwrap().definition());
    assert_eq!(after.mesh_options(), want);
    let bad = json!({"cloud": name, "degree": 6, "nu": 7, "nv": 7});
    let err = wire_add_fit_surface(&mut doc, &mut eval, &bad).unwrap_err();
    assert!(err.to_string().contains("1..=5"), "{err}");
}

fn assert_mesh_state(doc: &PartDocument, fid: FeatureId, solid: bool) {
    let s = as_surf(doc.features().get(fid).unwrap().definition());
    let SurfacingOperation::MeshSurface { iterations, .. } = s.operation() else {
        panic!("expected MeshSurface");
    };
    let want = Some(MeshFeatureOptions {
        solid,
        target_spans: None,
    });
    assert_eq!((*iterations, s.mesh_options()), (0, want));
}

#[test]
fn mesh_decouples_solid_from_iterations_on_add_and_edit() {
    let (mut doc, mut eval) = new_doc();
    let p = json!({ "path": sample_stl(), "solid": false });
    let (name, def) = wire_add_mesh(&mut doc, &mut eval, &p).unwrap();
    let fid = doc.append_feature(&name, def).unwrap();
    assert_mesh_state(&doc, fid, false);
    let e_arg = json!({"id": fid.0, "args": {"solid": true}});
    edit_wire(&mut doc, &mut eval, e_arg).unwrap();
    assert_mesh_state(&doc, fid, true);
    let e_sc = json!({"id": fid.0, "scalars": [{"index": 0, "value": "0"}]});
    edit_wire(&mut doc, &mut eval, e_sc).unwrap();
    assert_mesh_state(&doc, fid, false);
    let bad = json!({"id": fid.0, "scalars": [{"index": 0, "value": "2"}]});
    assert!(edit_wire(&mut doc, &mut eval, bad).is_err());
    let unk = json!({"id": fid.0, "args": {"bogus": true}});
    assert!(edit_wire(&mut doc, &mut eval, unk).is_err());
}

#[test]
fn network_v_curves_fill_sides_fit_cloud_convert_and_edit_bounds_enforced() {
    let (mut doc, mut eval) = new_doc();
    let net_z = |d: &mut PartDocument, e: &mut PartEvaluationService, z: f64| {
        let p = json!({
            "uCurves": [[[0.0,0.0,0.0],[3.0,0.0,0.0],[6.0,0.0,0.0]], [[0.0,6.0,0.0],[3.0,6.0,0.0],[6.0,6.0,0.0]]],
            "vCurves": [[[0.0,0.0,0.0],[0.0,3.0,0.0],[0.0,6.0,0.0]], [[3.0,0.0,0.0],[3.0,3.0,z],[3.0,6.0,0.0]], [[6.0,0.0,0.0],[6.0,3.0,0.0],[6.0,6.0,0.0]]]
        });
        as_surf(&wire_add_network_surface(d, e, &p).unwrap().1)
            .operation()
            .build_patch()
            .unwrap()
            .eval(0.5, 0.5)[2]
    };
    let (z0, z2) = (
        net_z(&mut doc, &mut eval, 0.0),
        net_z(&mut doc, &mut eval, 2.0),
    );
    assert!(
        z0.abs() < 1e-6 && (z2 - 1.0).abs() < 1e-4,
        "z0={z0} z2={z2}"
    );
    let (f1, _, _) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    let (f2, _, _) = add_network_patch(&mut doc, &mut eval, 8.0, 0.0);
    let (f3, _, _) = add_network_patch(&mut doc, &mut eval, 4.0, 6.0);
    assert!(
        wire_add_fill_surface(&mut doc, &mut eval, &json!({"continuity":"g1","sides":4})).is_err()
    );
    let (_, fill_def) =
        wire_add_fill_surface(&mut doc, &mut eval, &json!({"continuity":"g1","sides":3})).unwrap();
    for fid in [f1, f2, f3] {
        assert!(
            as_surf(&fill_def)
                .reads()
                .keys
                .contains(&FeatureReadKey::Feature(fid))
        );
    }
    let f1_name = doc.features().get(f1).unwrap().name().to_owned();
    for bad in [
        json!({"cloud":"no_such","degree":3,"nu":4,"nv":4}),
        json!({"cloud":f1_name,"degree":3,"nu":2,"nv":4}),
    ] {
        assert!(wire_add_fit_surface(&mut doc, &mut eval, &bad).is_err());
    }
    assert!(
        wire_add_fit_surface(
            &mut doc,
            &mut eval,
            &json!({"cloud":f1_name,"degree":3,"nu":4,"nv":4})
        )
        .is_ok()
    );
    assert!(
        wire_add_convert_to_base_feature(
            &mut doc,
            &mut eval,
            &json!({"bodyKey":"deadbeef","name":"Bad"})
        )
        .is_err()
    );
    let rb = json!({"targetFeatureId":f1.0,"degreeU":3,"degreeV":3,"spansU":2,"spansV":2});
    let (rname, rdef) = wire_add_rebuild_surface(&mut doc, &mut eval, &rb).unwrap();
    let rid = doc.append_feature(&rname, rdef).unwrap();
    let ff =
        crate::feature::freeform::FreeformDefinition::from_box(Default::default(), true).unwrap();
    let cage =
        crate::feature::surfacing_feature::freeform_to_subd_cage(&doc.to_eval_snapshot(), &ff)
            .unwrap();
    let subd = SurfacingOperation::SubdSurface {
        vertices: cage.vertices,
        faces: cage.faces,
        subdiv_levels: 1,
        edge_creases: Vec::new(),
        vertex_creases: Default::default(),
    };
    let sdef = SurfacingFeatureDefinition::new(subd).unwrap();
    let sid = doc
        .append_feature("Subd1", PartFeatureDefinition::Surfacing(Box::new(sdef)))
        .unwrap();
    for (id, val) in [(rid.0, "0"), (sid.0, "5")] {
        assert!(
            edit_wire(
                &mut doc,
                &mut eval,
                json!({"id":id,"scalars":[{"index":0,"value":val}]})
            )
            .is_err()
        );
    }
}

#[test]
fn convert_to_base_and_surface_resolve_preserve_fit_spans_and_mesh_solid() {
    let (mut doc, mut eval) = new_doc();
    let (f1, _, _) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    let src = doc.features().get(f1).unwrap().name().to_owned();
    let fit_p = json!({"cloud": src, "degree": 3, "nu": 6, "nv": 5});
    let (fit_name, fit_def) = wire_add_fit_surface(&mut doc, &mut eval, &fit_p).unwrap();
    let fit_fid = doc.append_feature(&fit_name, fit_def).unwrap();
    let (fit_bk, _) = eval_keys(&mut doc, &mut eval, fit_fid);
    let r = SurfacingGeometryRef::SurfaceBody {
        feature: fit_name,
        feature_id: Some(fit_fid),
        face_index: 0,
        reference_key: None,
    };
    let (patch, _) = resolve_surface_body_ref(&doc.to_eval_snapshot(), &r).unwrap();
    assert_eq!((patch.poles_u(), patch.poles_v()), (6, 5));
    let (_, fit_base) =
        wire_add_convert_to_base_feature(&mut doc, &mut eval, &json!({"bodyKey": fit_bk})).unwrap();
    let PartFeatureDefinition::NonParametricBase(fit_npb) = fit_base else {
        panic!("expected NonParametricBase for fitSurface");
    };
    let bs = fit_npb.body_definition().faces[0]
        .surface
        .bspline
        .as_ref()
        .unwrap();
    assert_eq!((bs.poles_u, bs.poles_v), (6, 5));
    let mesh_p = json!({"path": sample_stl(), "solid": true});
    let (mesh_name, mesh_def) = wire_add_mesh(&mut doc, &mut eval, &mesh_p).unwrap();
    let mesh_fid = doc.append_feature(&mesh_name, mesh_def).unwrap();
    let (mesh_bk, _) = eval_keys(&mut doc, &mut eval, mesh_fid);
    let (_, mesh_base) =
        wire_add_convert_to_base_feature(&mut doc, &mut eval, &json!({"bodyKey": mesh_bk}))
            .unwrap();
    let PartFeatureDefinition::NonParametricBase(mesh_npb) = mesh_base else {
        panic!("expected NonParametricBase for mesh");
    };
    let body = mesh_npb.body_definition();
    assert!(body.solid && body.faces.len() == 4, "body={body:?}");
}
