// SPDX-License-Identifier: GPL-2.0-only
//! Round-11 regression tests for `#4251` persistent face-key resolution, boundary replay error
//! propagation, joined 5–8 sided replay, non-direct 4-edge loop replay, and closed B-Rep rim
//! quarter-arc G1/G2 alignment.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        non_parametric_base::{
            BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
            NonParametricBaseDefinition, NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
        surfacing_feature::{
            SquareBoundaryConstraint, SquareBoundaryOptions, SurfacingEvalOptions,
            SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation, resolve_surface_body_ref,
        },
    },
    features::{
        wire_surfacing_curves::wire_add_cv_curve, wire_surfacing_fill::wire_add_fill_surface,
        wire_surfacing_primary::wire_add_boundary_patch,
    },
    kernel::body_queries::hex_key,
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
        symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn new_doc(name: &str) -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(942).unwrap(), name),
        PartEvaluationService::new(),
    )
}

fn as_surf(def: &PartFeatureDefinition) -> &SurfacingFeatureDefinition {
    let PartFeatureDefinition::Surfacing(s) = def else {
        panic!("expected Surfacing definition");
    };
    s
}

fn slot_solid(ev: &crate::eval::EvaluatedPart, fid: FeatureId) -> &crate::kernel::NamedSolid {
    ev.evaluation()
        .ordered_body_slots()
        .find(|((id, _), _)| *id == fid)
        .expect("evaluated solid slot")
        .1
}

fn add_cv(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let p = json!({ "degree": 1, "points": pts });
    let (name, def) = wire_add_cv_curve(doc, eval, &p).unwrap();
    let fid = doc.append_feature(&name, def).unwrap();
    let ev = eval.evaluate(doc).unwrap();
    let bk = hex_key(
        slot_solid(&ev, fid)
            .body_reference_key(ev.scope(), ev.document_guid())
            .unwrap(),
    );
    (fid, bk)
}

fn replace_cv(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
    pts: Vec<[f64; 3]>,
) {
    let p = json!({ "degree": 1, "points": pts });
    let (_, def) = wire_add_cv_curve(doc, eval, &p).unwrap();
    doc.replace_feature(fid, def).unwrap();
}

fn add_patch_feature(doc: &mut PartDocument, name: &str, patch: NurbsSurfacePatch) -> FeatureId {
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: patch,
        distance: 0.0,
    };
    let def = SurfacingFeatureDefinition::new(op).unwrap();
    doc.append_feature(name, PartFeatureDefinition::Surfacing(Box::new(def)))
        .unwrap()
}

fn replace_patch_feature(doc: &mut PartDocument, fid: FeatureId, patch: NurbsSurfacePatch) {
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: patch,
        distance: 0.0,
    };
    let def = SurfacingFeatureDefinition::new(op).unwrap();
    doc.replace_feature(fid, PartFeatureDefinition::Surfacing(Box::new(def)))
        .unwrap();
}

fn two_face_npb_body() -> BrepBodyModel {
    let p0 = primitive_plane([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let p1 = primitive_plane([0.0, 0.0, 7.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let mk_face = |p: &NurbsSurfacePatch| BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".into(),
            bspline: Some(p.to_bspline_surface_model()),
            ..Default::default()
        },
        ..Default::default()
    };
    BrepBodyModel {
        solid: false,
        faces: vec![mk_face(&p0), mk_face(&p1)],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0, 1] }],
            wires: Vec::new(),
        }],
        ..Default::default()
    }
}

#[test]
fn surface_body_ref_resolves_by_persistent_face_key_before_face_index() {
    let (mut doc, mut eval) = new_doc("face-key-resolve");
    let npb =
        NonParametricBaseDefinition::new(two_face_npb_body(), NonParametricBaseOutputType::Surface)
            .unwrap();
    let fid = doc
        .append_feature(
            "TwoFace",
            PartFeatureDefinition::NonParametricBase(Box::new(npb)),
        )
        .unwrap();
    let ev = eval.evaluate(&mut doc).unwrap();
    let solid = slot_solid(&ev, fid);
    let keys: Vec<String> = solid
        .face_reference_keys(ev.scope(), ev.document_guid())
        .unwrap()
        .iter()
        .map(|k| hex_key(k))
        .collect();
    assert_eq!(keys.len(), 2);

    // Deliberately pass face_index = 0 with face[1]'s persistent reference_key -> must resolve face[1] (z=7).
    let by_key = SurfacingGeometryRef::SurfaceBody {
        feature: "TwoFace".into(),
        feature_id: Some(fid),
        face_index: 0,
        reference_key: Some(keys[1].clone()),
    };
    let (patch_1, _) = resolve_surface_body_ref(&doc.to_eval_snapshot(), &by_key).unwrap();
    assert!((patch_1.eval(0.5, 0.5)[2] - 7.0).abs() < 1e-6);

    // Invalid persistent face key must fail (never silently fall back to face_index).
    let bad_key = SurfacingGeometryRef::SurfaceBody {
        feature: "TwoFace".into(),
        feature_id: Some(fid),
        face_index: 0,
        reference_key: Some("deadbeef".into()),
    };
    assert!(resolve_surface_body_ref(&doc.to_eval_snapshot(), &bad_key).is_err());

    // Legacy recipe (`reference_key: None`) still falls back to `face_index`.
    let legacy = SurfacingGeometryRef::SurfaceBody {
        feature: "TwoFace".into(),
        feature_id: Some(fid),
        face_index: 1,
        reference_key: None,
    };
    let (patch_legacy, _) = resolve_surface_body_ref(&doc.to_eval_snapshot(), &legacy).unwrap();
    assert!((patch_legacy.eval(0.5, 0.5)[2] - 7.0).abs() < 1e-6);

    // `adjacent_bspline_boundary_for_edge` returns the persistent hex face key from NamedSolid.
    let edge_keys = solid
        .edge_reference_keys(ev.scope(), ev.document_guid())
        .unwrap();
    let found_key = edge_keys.iter().find_map(|ek| {
        solid
            .adjacent_bspline_boundary_for_edge(ev.scope(), ev.document_guid(), &hex_key(ek))
            .ok()?
            .map(|(_, _, fk)| fk)
    });
    assert!(keys.contains(&found_key.expect("adjacent face key")));
}

#[test]
fn resolve_full_propagates_broken_master_and_guide_rail_refs() {
    let (doc, _) = new_doc("boundary-error-prop");
    let master = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let op = SurfacingOperation::Square {
        c0: NurbsCurve3D::line([0., 0., 0.], [4., 0., 0.]),
        c1: NurbsCurve3D::line([0., 4., 0.], [4., 4., 0.]),
        d0: NurbsCurve3D::line([0., 0., 0.], [0., 4., 0.]),
        d1: NurbsCurve3D::line([4., 0., 0.], [4., 4., 0.]),
        crown: 0.0,
        boundary_continuity: Some(ContinuityOrder::G1Tangent),
    };
    let bad_master = SquareBoundaryOptions {
        constraints: vec![SquareBoundaryConstraint {
            slave_edge: SurfaceBoundaryEdge::VMin,
            master_surface: master,
            master_edge: SurfaceBoundaryEdge::VMax,
            continuity: ContinuityOrder::G1Tangent,
            tangent_scale: 1.0,
            param_range: None,
            master_param_range: None,
            master_ref: Some(SurfacingGeometryRef::surface_body("MissingSurface", 0)),
        }],
        guide_rails: Vec::new(),
        guide_rail_refs: Vec::new(),
    };
    let def1 = SurfacingFeatureDefinition::new_with_eval_options(
        op.clone(),
        SurfacingInputRefs::default(),
        SurfacingEvalOptions {
            mesh_options: None,
            boundary_options: Some(bad_master),
        },
    )
    .unwrap();
    assert!(
        def1.resolve_full_with_snapshot(&doc.to_eval_snapshot(), None)
            .is_err()
    );

    let bad_rail = SquareBoundaryOptions {
        constraints: Vec::new(),
        guide_rails: vec![NurbsCurve3D::line([2., 0., 0.], [2., 4., 0.])],
        guide_rail_refs: vec![SurfacingGeometryRef::sketch_curve("MissingSketch", Some(0))],
    };
    let def2 = SurfacingFeatureDefinition::new_with_eval_options(
        op,
        SurfacingInputRefs::default(),
        SurfacingEvalOptions {
            mesh_options: None,
            boundary_options: Some(bad_rail),
        },
    )
    .unwrap();
    assert!(
        def2.resolve_full_with_snapshot(&doc.to_eval_snapshot(), None)
            .is_err()
    );
}

fn tilted_wing(x0: f64, x1: f64, y0: f64, y1: f64, z_lift: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 3]; 3];
    for (iu, col) in grid.iter_mut().enumerate() {
        let x = x0 + (x1 - x0) * (iu as f64 / 2.0);
        for (iv, pt) in col.iter_mut().enumerate() {
            let y = y0 + (y1 - y0) * (iv as f64 / 2.0);
            *pt = [x, y, z_lift];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 2, knots.clone(), knots, grid, None).unwrap()
}

#[test]
fn joined_six_sided_fill_replays_when_upstream_master_surfaces_move() {
    let (mut doc, mut eval) = new_doc("six-sided-replay");
    let f_b0 = add_patch_feature(&mut doc, "B0", tilted_wing(0.0, 3.0, -4.0, 0.0, 0.0));
    let f_b1 = add_patch_feature(&mut doc, "B1", tilted_wing(3.0, 6.0, -4.0, 0.0, 0.0));
    let f_r = add_patch_feature(&mut doc, "R", tilted_wing(6.0, 10.0, 0.0, 6.0, 0.0));
    let f_t1 = add_patch_feature(&mut doc, "T1", tilted_wing(3.0, 6.0, 6.0, 10.0, 0.0));
    let f_t0 = add_patch_feature(&mut doc, "T0", tilted_wing(0.0, 3.0, 6.0, 10.0, 0.0));
    let f_l = add_patch_feature(&mut doc, "L", tilted_wing(-4.0, 0.0, 0.0, 6.0, 0.0));

    let fill_p = json!({ "sides": 6, "continuity": "G1" });
    let (fname, fdef) = wire_add_fill_surface(&mut doc, &mut eval, &fill_p).unwrap();
    let fill_id = doc.append_feature(&fname, fdef).unwrap();
    let initial_opts = as_surf(doc.features().get(fill_id).unwrap().definition())
        .boundary_options()
        .expect("fill boundary options");
    assert!(
        initial_opts
            .constraints
            .iter()
            .any(|c| c.param_range.is_some()),
        "6-sided fill must carry joined sub-range constraints"
    );

    // Lift all 6 upstream master surfaces by Z = +2.5 cm and replay!
    for (fid, patch) in [
        (f_b0, tilted_wing(0.0, 3.0, -4.0, 0.0, 2.5)),
        (f_b1, tilted_wing(3.0, 6.0, -4.0, 0.0, 2.5)),
        (f_r, tilted_wing(6.0, 10.0, 0.0, 6.0, 2.5)),
        (f_t1, tilted_wing(3.0, 6.0, 6.0, 10.0, 2.5)),
        (f_t0, tilted_wing(0.0, 3.0, 6.0, 10.0, 2.5)),
        (f_l, tilted_wing(-4.0, 0.0, 0.0, 6.0, 2.5)),
    ] {
        replace_patch_feature(&mut doc, fid, patch);
    }

    let fill_def = as_surf(doc.features().get(fill_id).unwrap().definition());
    let resolved = fill_def
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(fill_id))
        .expect("6-sided fill replay");
    let patch = resolved
        .operation
        .build_patch_with_options(&resolved.eval_options())
        .expect("6-sided patch eval");
    for &(u, v) in &[
        (0.25, 0.0),
        (0.75, 0.0),
        (0.25, 1.0),
        (0.75, 1.0),
        (0.5, 0.5),
    ] {
        assert!(
            (patch.eval(u, v)[2] - 2.5).abs() < 1e-4,
            "joined 6-sided fill did not follow moved masters at ({u},{v}): {:?}",
            patch.eval(u, v)
        );
    }
}

#[test]
fn non_direct_four_edge_loop_boundary_patch_replays_when_parent_curves_change() {
    let (mut doc, mut eval) = new_doc("non-direct-4-loop");
    // Standard CCW rectangle loop (e2 & e3 run head-to-tail -> non-direct order).
    let (f0, k0) = add_cv(&mut doc, &mut eval, vec![[0., 0., 0.], [6., 0., 0.]]);
    let (f1, k1) = add_cv(&mut doc, &mut eval, vec![[6., 0., 0.], [6., 4., 0.]]);
    let (f2, k2) = add_cv(&mut doc, &mut eval, vec![[6., 4., 0.], [0., 4., 0.]]);
    let (f3, k3) = add_cv(&mut doc, &mut eval, vec![[0., 4., 0.], [0., 0., 0.]]);

    let bp_p = json!({ "edgeLoopRefs": [k0, k1, k2, k3], "condition": "free" });
    let (bname, bdef) = wire_add_boundary_patch(&mut doc, &mut eval, &bp_p).unwrap();
    assert_eq!(as_surf(&bdef).input_refs().sketch_curve_refs.len(), 4);
    let bp_id = doc.append_feature(&bname, bdef).unwrap();

    // Stretch AND translate the whole rectangle by (+20, +10, +3) with width=10, height=8.
    replace_cv(
        &mut doc,
        &mut eval,
        f0,
        vec![[20., 10., 3.], [30., 10., 3.]],
    );
    replace_cv(
        &mut doc,
        &mut eval,
        f1,
        vec![[30., 10., 3.], [30., 18., 3.]],
    );
    replace_cv(
        &mut doc,
        &mut eval,
        f2,
        vec![[30., 18., 3.], [20., 18., 3.]],
    );
    replace_cv(
        &mut doc,
        &mut eval,
        f3,
        vec![[20., 18., 3.], [20., 10., 3.]],
    );

    let def = as_surf(doc.features().get(bp_id).unwrap().definition());
    let resolved = def
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(bp_id))
        .expect("4-edge loop replay");
    let patch = resolved
        .operation
        .build_patch_with_options(&resolved.eval_options())
        .expect("replayed patch");
    let mid = patch.eval(0.5, 0.5);
    assert!(
        vec3::dist(mid, [25.0, 14.0, 3.0]) < 1e-4,
        "replayed 4-edge boundaryPatch center={mid:?}, expected [25, 14, 3]"
    );
}
