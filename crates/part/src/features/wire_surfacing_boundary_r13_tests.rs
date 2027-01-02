// SPDX-License-Identifier: GPL-2.0-only
//! Round-13 regression tests for `#4251` mixed B-Rep + sketch/CV curve joined-side associative
//! replay on 5-sided `boundaryPatch` features.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::{
        wire_surfacing_curves::wire_add_cv_curve, wire_surfacing_primary::wire_add_boundary_patch,
    },
    kernel::body_queries::hex_key,
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3,
};
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn new_doc(name: &str) -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(944).unwrap(), name),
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
    degree: usize,
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let p = json!({ "degree": degree, "points": pts });
    let (prefix, def) = wire_add_cv_curve(doc, eval, &p).unwrap();
    let name = super::wire::next_feature_name(doc, &prefix);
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
    degree: usize,
    pts: Vec<[f64; 3]>,
) {
    let p = json!({ "degree": degree, "points": pts });
    let (_, def) = wire_add_cv_curve(doc, eval, &p).unwrap();
    doc.replace_feature(fid, def).unwrap();
}

fn bowed_front_wing(z_bow: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 3]; 3];
    for (iu, col) in grid.iter_mut().enumerate() {
        let x = 3.0 * (iu as f64 / 2.0);
        for (iv, pt) in col.iter_mut().enumerate() {
            let y = -4.0 + 4.0 * (iv as f64 / 2.0);
            let z = if iu == 1 && iv == 2 { z_bow } else { 0.0 };
            *pt = [x, y, z];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 2, knots.clone(), knots, grid, None).unwrap()
}

fn add_patch_feature(doc: &mut PartDocument, name: &str, patch: NurbsSurfacePatch) -> FeatureId {
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: patch,
        base_body: None,
        distance: 0.0,
        recipe: Default::default(),
    };
    let def = SurfacingFeatureDefinition::new(op).unwrap();
    doc.append_feature(name, PartFeatureDefinition::Surfacing(Box::new(def)))
        .unwrap()
}

fn replace_patch_feature(doc: &mut PartDocument, fid: FeatureId, patch: NurbsSurfacePatch) {
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: patch,
        base_body: None,
        distance: 0.0,
        recipe: Default::default(),
    };
    let def = SurfacingFeatureDefinition::new(op).unwrap();
    doc.replace_feature(fid, PartFeatureDefinition::Surfacing(Box::new(def)))
        .unwrap();
}

fn front_edge_key(ev: &crate::eval::EvaluatedPart, fid: FeatureId) -> String {
    let solid = slot_solid(ev, fid);
    let (sc, dg) = (ev.scope(), ev.document_guid());
    solid
        .edge_reference_keys(sc, dg)
        .unwrap()
        .into_iter()
        .map(|k| hex_key(&k))
        .find(|ek| {
            let Ok(Some((p, side, _))) = solid.adjacent_bspline_boundary_for_edge(sc, dg, ek)
            else {
                return false;
            };
            let s = crate::feature::surfacing_feature::to_edge_side(side);
            crate::surfacing::fillets_blends::extract_edge_curve(&p, s)
                .is_ok_and(|c| vec3::dist(c.normalized_domain().eval(0.5), [1.5, 0., 0.]) < 1e-3)
        })
        .expect("y=0 edge key on front wing")
}

#[test]
fn joined_five_sided_mixed_brep_and_sketch_side_refreshes_edited_sketch_segment() {
    let (mut doc, mut eval) = new_doc("five-sided-mixed-sketch-edit");
    let f_b0 = add_patch_feature(&mut doc, "B0", bowed_front_wing(0.0));
    let ev0 = eval.evaluate(&mut doc).unwrap();
    let k_b0 = front_edge_key(&ev0, f_b0);
    let (f1, k1) = add_cv(&mut doc, &mut eval, 1, vec![[3., 0., 0.], [6., 0., 0.]]);
    let (_, k2) = add_cv(&mut doc, &mut eval, 1, vec![[6., 0., 0.], [6., 6., 0.]]);
    let (_, k3) = add_cv(&mut doc, &mut eval, 1, vec![[6., 6., 0.], [0., 6., 0.]]);
    let (_, k4) = add_cv(&mut doc, &mut eval, 1, vec![[0., 6., 0.], [0., 0., 0.]]);

    let bp_p = json!({ "edgeLoopRefs": [k_b0, k1, k2, k3, k4], "condition": "g1" });
    let (bname, bdef) = wire_add_boundary_patch(&mut doc, &mut eval, &bp_p).unwrap();
    let bp_id = doc.append_feature(&bname, bdef).unwrap();

    let opts = as_surf(doc.features().get(bp_id).unwrap().definition())
        .boundary_options()
        .expect("mixed 5-sided boundary options");
    assert_eq!(opts.constraints.len(), 1);
    assert!(
        opts.side_curve_refs.iter().any(|s| s.param_range.is_some()),
        "joined sketch segment must persist associative subrange curve_ref"
    );

    // 1. Edit ONLY the sketch/CV curve segment on the joined side (midpoint Z = 1.8).
    replace_cv(
        &mut doc,
        &mut eval,
        f1,
        2,
        vec![[3., 0., 0.], [4.5, 0., 3.6], [6., 0., 0.]],
    );
    let def = as_surf(doc.features().get(bp_id).unwrap().definition());
    let res1 = def
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(bp_id))
        .expect("mixed 5-sided sketch-segment replay");
    let p1 = res1
        .operation
        .build_patch_with_options(&res1.eval_options())
        .expect("mixed 5-sided patch eval after sketch edit");
    let pts1: Vec<[f64; 3]> = (0..=40).map(|i| p1.eval(i as f64 / 40., 0.)).collect();
    let max_brep1 = pts1
        .iter()
        .filter(|p| p[0] < 2.5)
        .fold(0.0_f64, |a, p| a.max(p[2].abs()));
    let max_sk1 = pts1
        .iter()
        .filter(|p| p[0] > 3.0)
        .fold(0.0_f64, |a, p| a.max(p[2]));
    assert!(max_brep1 < 1e-4, "B-Rep segment drifted: {max_brep1}");
    assert!(
        (max_sk1 - 1.8).abs() < 0.15,
        "edited sketch segment on joined side stayed stale: max_sk={max_sk1}"
    );

    // 2. Edit BOTH the B-Rep wing (bow +1.8) AND the sketch curve (bow -1.8) simultaneously.
    replace_patch_feature(&mut doc, f_b0, bowed_front_wing(3.6));
    replace_cv(
        &mut doc,
        &mut eval,
        f1,
        2,
        vec![[3., 0., 0.], [4.5, 0., -3.6], [6., 0., 0.]],
    );
    let def2 = as_surf(doc.features().get(bp_id).unwrap().definition());
    let res2 = def2
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(bp_id))
        .expect("mixed 5-sided dual replay");
    let p2 = res2
        .operation
        .build_patch_with_options(&res2.eval_options())
        .expect("mixed 5-sided patch eval after dual edit");
    let pts2: Vec<[f64; 3]> = (0..=40).map(|i| p2.eval(i as f64 / 40., 0.)).collect();
    let max_brep2 = pts2
        .iter()
        .filter(|p| p[0] < 3.0)
        .fold(0.0_f64, |a, p| a.max(p[2]));
    let min_sk2 = pts2
        .iter()
        .filter(|p| p[0] > 3.0)
        .fold(0.0_f64, |a, p| a.min(p[2]));
    assert!((max_brep2 - 1.8).abs() < 0.15, "max_brep2={max_brep2}");
    assert!((min_sk2 + 1.8).abs() < 0.15, "min_sk2={min_sk2}");
}

fn assert_square_corners_watertight(op: &SurfacingOperation) {
    let SurfacingOperation::Square { c0, c1, d0, d1, .. } = op else {
        panic!("expected Square operation");
    };
    let (c0, c1, d0, d1) = (
        c0.normalized_domain(),
        c1.normalized_domain(),
        d0.normalized_domain(),
        d1.normalized_domain(),
    );
    let tol = crate::tolerances::CONFUSION_TOL;
    let corners = [
        ("c0(0)-d0(0)", vec3::dist(c0.eval(0.0), d0.eval(0.0))),
        ("c0(1)-d1(0)", vec3::dist(c0.eval(1.0), d1.eval(0.0))),
        ("c1(0)-d0(1)", vec3::dist(c1.eval(0.0), d0.eval(1.0))),
        ("c1(1)-d1(1)", vec3::dist(c1.eval(1.0), d1.eval(1.0))),
    ];
    for (label, gap) in corners {
        assert!(gap < tol, "corner {label} gap {gap} >= {tol}");
    }
}

#[test]
fn two_edge_boundary_patch_replay_regenerates_watertight_closing_edges() {
    let (mut doc, mut eval) = new_doc("two-edge-square-replay");
    let (_, k0) = add_cv(&mut doc, &mut eval, 1, vec![[0., 0., 0.], [6., 0., 0.]]);
    let (f1, k1) = add_cv(&mut doc, &mut eval, 1, vec![[0., 6., 0.], [6., 6., 0.]]);
    let (bname, bdef) =
        wire_add_boundary_patch(&mut doc, &mut eval, &json!({ "edgeLoopRefs": [k0, k1] })).unwrap();
    let bp_id = doc.append_feature(&bname, bdef).unwrap();

    // Move the second curve in Y and bow its midpoint in Z.
    replace_cv(
        &mut doc,
        &mut eval,
        f1,
        2,
        vec![[0., 9., 2.], [3., 9., 5.], [6., 9., 2.]],
    );
    let def = as_surf(doc.features().get(bp_id).unwrap().definition());
    let res = def
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(bp_id))
        .expect("2-edge square associative replay");
    assert_square_corners_watertight(&res.operation);
    let patch = res
        .operation
        .build_patch_with_options(&res.eval_options())
        .expect("2-edge square patch eval");
    assert!(vec3::dist(patch.eval(0.0, 1.0), [0., 9., 2.]) < 1e-5);
    assert!(vec3::dist(patch.eval(1.0, 1.0), [6., 9., 2.]) < 1e-5);
    assert!(vec3::dist(patch.eval(0.5, 1.0), [3., 9., 3.5]) < 1e-5);
}

#[test]
fn three_edge_boundary_patch_replay_regenerates_watertight_degenerate_apex() {
    let (mut doc, mut eval) = new_doc("three-edge-square-replay");
    let (_, k0) = add_cv(&mut doc, &mut eval, 1, vec![[0., 0., 0.], [6., 0., 0.]]);
    let (f1, k1) = add_cv(&mut doc, &mut eval, 1, vec![[6., 0., 0.], [3., 6., 0.]]);
    let (f2, k2) = add_cv(&mut doc, &mut eval, 1, vec![[3., 6., 0.], [0., 0., 0.]]);
    let (bname, bdef) = wire_add_boundary_patch(
        &mut doc,
        &mut eval,
        &json!({ "edgeLoopRefs": [k0, k1, k2] }),
    )
    .unwrap();
    let bp_id = doc.append_feature(&bname, bdef).unwrap();

    // Move the shared apex from [3, 6, 0] to [4, 9, 3].
    let new_apex = [4., 9., 3.];
    replace_cv(&mut doc, &mut eval, f1, 1, vec![[6., 0., 0.], new_apex]);
    replace_cv(&mut doc, &mut eval, f2, 1, vec![new_apex, [0., 0., 0.]]);

    let def = as_surf(doc.features().get(bp_id).unwrap().definition());
    let res = def
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(bp_id))
        .expect("3-edge square associative replay");
    assert_square_corners_watertight(&res.operation);
    let patch = res
        .operation
        .build_patch_with_options(&res.eval_options())
        .expect("3-edge square patch eval");
    assert!(vec3::dist(patch.eval(0.0, 1.0), new_apex) < 1e-5);
    assert!(vec3::dist(patch.eval(0.5, 1.0), new_apex) < 1e-5);
    assert!(vec3::dist(patch.eval(1.0, 1.0), new_apex) < 1e-5);
}

#[test]
fn four_edge_square_with_associative_v_and_curved_u_preserves_curved_u_on_replay() {
    use crate::feature::surfacing_feature::{
        SquareBoundaryCurveSegment, SquareBoundaryOptions, SurfacingEvalOptions,
        SurfacingGeometryRef, SurfacingInputRefs,
    };
    use crate::surfacing::{NurbsCurve3D, symmetry::SurfaceBoundaryEdge};

    let (mut doc, mut eval) = new_doc("four-edge-curved-u-replay");
    let (f0, _) = add_cv(&mut doc, &mut eval, 1, vec![[0., 0., 0.], [6., 0., 0.]]);
    let (f1, _) = add_cv(&mut doc, &mut eval, 1, vec![[0., 6., 0.], [6., 6., 0.]]);
    let c0_name = doc.features().get(f0).unwrap().name().to_owned();
    let c1_name = doc.features().get(f1).unwrap().name().to_owned();

    // Curved unconstrained UMin / UMax boundaries (degree-2 Beziers bowed in X and Z).
    let d0_curved =
        NurbsCurve3D::from_cvs(2, vec![[0., 0., 0.], [-1.5, 3., 2.4], [0., 6., 0.]], None)
            .expect("curved UMin");
    let d1_curved =
        NurbsCurve3D::from_cvs(2, vec![[6., 0., 0.], [7.5, 3., -2.0], [6., 6., 0.]], None)
            .expect("curved UMax");
    let op = SurfacingOperation::Square {
        c0: NurbsCurve3D::line([0., 0., 0.], [6., 0., 0.]),
        c1: NurbsCurve3D::line([0., 6., 0.], [6., 6., 0.]),
        d0: d0_curved.clone(),
        d1: d1_curved.clone(),
        crown: 0.0,
        boundary_continuity: None,
        fill: Default::default(),
    };
    let opts = SquareBoundaryOptions {
        side_curve_refs: vec![
            SquareBoundaryCurveSegment {
                slave_edge: SurfaceBoundaryEdge::VMin,
                param_range: None,
                source_param_range: None,
                curve_ref: SurfacingGeometryRef::model_edge(c0_name, 0),
                implied: None,
                implied_scale: 1.0,
            },
            SquareBoundaryCurveSegment {
                slave_edge: SurfaceBoundaryEdge::VMax,
                param_range: None,
                source_param_range: None,
                curve_ref: SurfacingGeometryRef::model_edge(c1_name, 0),
                implied: None,
                implied_scale: 1.0,
            },
        ],
        ..Default::default()
    };
    let def = SurfacingFeatureDefinition::new_with_eval_options(
        op,
        SurfacingInputRefs::default(),
        SurfacingEvalOptions {
            mesh_options: None,
            boundary_options: Some(opts),
        },
    )
    .expect("4-edge square definition");
    let sq_id = doc
        .append_feature(
            "CurvedSideSquare",
            PartFeatureDefinition::Surfacing(Box::new(def)),
        )
        .unwrap();

    // Bow the associative VMax parent curve in Z while keeping corner endpoints fixed.
    replace_cv(
        &mut doc,
        &mut eval,
        f1,
        2,
        vec![[0., 6., 0.], [3., 6., 3.2], [6., 6., 0.]],
    );
    let stored = as_surf(doc.features().get(sq_id).unwrap().definition());
    let resolved = stored
        .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(sq_id))
        .expect("4-edge curved-U square associative replay");
    let SurfacingOperation::Square { c1, d0, d1, .. } = &resolved.operation else {
        panic!("expected Square operation");
    };
    assert_eq!(
        d0.degree, 2,
        "UMin curved degree must not be clobbered to 1"
    );
    assert_eq!(
        d1.degree, 2,
        "UMax curved degree must not be clobbered to 1"
    );
    assert_eq!(d0.control_points, d0_curved.control_points);
    assert_eq!(d1.control_points, d1_curved.control_points);
    assert!(
        vec3::dist(c1.normalized_domain().eval(0.5), [3., 6., 1.6]) < 1e-5,
        "VMax parent curve edit must still refresh c1"
    );
    let patch = resolved
        .operation
        .build_patch_with_options(&resolved.eval_options())
        .expect("4-edge square patch eval");
    assert!(vec3::dist(patch.eval(0.0, 0.5), d0_curved.eval(0.5)) < 1e-4);
    assert!(vec3::dist(patch.eval(1.0, 0.5), d1_curved.eval(0.5)) < 1e-4);
    assert!(vec3::dist(patch.eval(0.5, 1.0), [3., 6., 1.6]) < 1e-4);
}
