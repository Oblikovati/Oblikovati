// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests verifying blend tolerance-budget enforcement (#4234).
use super::{
    DOC_STR,
    fixture::{build_sketch, empty_snapshot, ln},
    rod_setup::resolution,
};
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus,
        chamfer::ChamferDefinition,
        fillet::FilletDefinition,
        sketch_prism::{
            PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection,
        },
        work_geometry::DatumLength,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

fn decode_hex_key(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn fixed_policy(max_tol: f64) -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: max_tol,
    })
}

fn add_box_cut(
    history: &mut DocumentEditHistory,
    sketch_id: DocumentSketchId,
    sel: SketchPrismSelection,
    target_bk: Vec<u8>,
) -> crate::tests::harness::oblikovati_model::feature::FeatureId {
    let def = SketchPrismDefinition::new(
        sketch_id,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Cut, target_bk)
    .unwrap();
    let tok = history.begin("LaterCut").unwrap();
    let cid = history
        .edit(&tok, |s, ids| s.create_sketch_prism("LaterCut", def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    cid
}

#[test]
fn over_budget_fillet_is_rejected_in_mm_without_poisoning_subsequent_cut() {
    let document: DocumentGuid = DOC_STR.parse().unwrap();
    let mut snapshot = empty_snapshot();
    let add_circle =
        |snap: &mut crate::tests::harness::oblikovati_model::history::DocumentSnapshot,
         id: DocumentSketchId,
         name: &str,
         plane: SketchPlane,
         c_id: u64,
         center: [f64; 2],
         r: f64| {
            let mut sk = Sketch2D::default();
            let (c, cir) = (SketchEntityId(c_id), SketchEntityId(c_id + 1));
            sk.add_point(c, center).unwrap();
            sk.add_circle(cir, c, r).unwrap();
            snap.sketches.add(id, name, plane, sk).unwrap();
            snap.sketches = snap
                .solve_document_sketches(Default::default(), || false)
                .candidate;
            SketchPrismSelection {
                outer: vec![SketchDirectedCurve {
                    curve: cir,
                    reversed: false,
                }],
                holes: Vec::new(),
            }
        };
    let base_sel = add_circle(
        &mut snapshot,
        DocumentSketchId(1),
        "CylA",
        SketchPlane::xy(),
        10,
        [0.0, 0.0],
        2.0,
    );
    let boss_sel = add_circle(
        &mut snapshot,
        DocumentSketchId(2),
        "CylB",
        SketchPlane::new(
            [0.0, 0.0, 2.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            Default::default(),
        )
        .unwrap(),
        20,
        [0.0, 0.0],
        1.2,
    );
    let cut_sel = add_circle(
        &mut snapshot,
        DocumentSketchId(3),
        "Cut",
        SketchPlane::xy(),
        30,
        [0.0, 0.0],
        0.5,
    );
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let d1 = SketchPrismDefinition::new(
        DocumentSketchId(1),
        base_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(4.0),
        ],
    )
    .unwrap();
    let tok = history.begin("Base").unwrap();
    let id1 = history
        .edit(&tok, |s, ids| s.create_sketch_prism("Base", d1, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let bk1 = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        res.body(id1)
            .unwrap()
            .body_reference_key(&history, document)
            .unwrap()
            .to_vec()
    };
    let d2 = SketchPrismDefinition::new(
        DocumentSketchId(2),
        boss_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(3.5),
        ],
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Join, bk1)
    .unwrap();
    let tok = history.begin("Boss").unwrap();
    let id2 = history
        .edit(&tok, |s, ids| s.create_sketch_prism("Boss", d2, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let (bk2, base_tol, saddle_edge) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id2).unwrap();
        let base_tol = body.achieved_tolerance().unwrap();
        // Saddle intersection between CylA (R=2 along Z) and CylB (R=1.2 along -Y at z=2): passes through (0, -2, 3.2).
        let loc = body
            .body_locate_using_point(&history, document, [0.0, -2.0, 3.2], "edge", 0.1)
            .unwrap();
        assert!(loc.found, "expected cylinder-cylinder saddle edge");
        (
            body.body_reference_key(&history, document)
                .unwrap()
                .to_vec(),
            base_tol,
            decode_hex_key(&loc.entity.key),
        )
    };
    let fdef =
        FilletDefinition::new(bk2.clone(), vec![saddle_edge], DatumLength::Constant(0.25)).unwrap();
    let tok = history.begin("SaddleFillet").unwrap();
    let fid = history
        .edit(&tok, |s, ids| s.create_fillet("SaddleFillet", fdef, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Under normal budget, fillet succeeds and records achieved_tolerance.
    let achieved = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        res.body(fid)
            .expect("saddle fillet must succeed within normal tolerance")
            .achieved_tolerance()
            .expect("fillet must report achieved_tolerance")
    };
    let base_max = base_tol.vertex.max(base_tol.edge).max(base_tol.face);
    let fillet_max = achieved.vertex.max(achieved.edge).max(achieved.face);
    assert!(
        fillet_max > base_max * 2.0,
        "expected curved fillet tolerance ({fillet_max}) to exceed base tolerance ({base_max})"
    );

    // Under strict_cap (between base_max and fillet_max), the fillet is rejected and does NOT replace bk2.
    let strict_cap = (base_max + fillet_max) * 0.5;
    let strict = fixed_policy(strict_cap);
    {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, strict);
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let f_status = &res
            .health()
            .iter()
            .find(|h| h.feature == fid)
            .unwrap()
            .status;
        let ferr = format!("{f_status:?}");
        assert!(
            ferr.contains("exceeds maximum")
                && ferr.contains("mm")
                && ferr.contains("edge#")
                && !ferr.contains("[79,"),
            "expected readable mm tolerance failure: {ferr}"
        );
        assert!(
            res.body(fid).is_none() && res.body(id2).is_some(),
            "rejected fillet must not replace or poison the source body"
        );
    }

    // Undo the rejected fillet (matching host rollback) and verify a subsequent cut succeeds cleanly.
    history.undo().unwrap();
    let cid = add_box_cut(&mut history, DocumentSketchId(3), cut_sel, bk2);
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, strict);
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let c_status = &res
        .health()
        .iter()
        .find(|h| h.feature == cid)
        .unwrap()
        .status;
    assert_eq!(
        *c_status,
        FeatureEvaluationStatus::Healthy,
        "subsequent cut must succeed on the unpoisoned body"
    );
}

#[test]
fn over_budget_chamfer_is_rejected_in_mm_without_poisoning_subsequent_cut() {
    let document: DocumentGuid = DOC_STR.parse().unwrap();
    let mut snapshot = empty_snapshot();
    let base_sel = build_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Block",
        SketchPlane::xy(),
        &[
            ln([0.0, 0.0], [100.0, 0.0], false),
            ln([100.0, 0.0], [100.0, 100.0], false),
            ln([100.0, 100.0], [0.0, 100.0], false),
            ln([0.0, 100.0], [0.0, 0.0], false),
        ],
    );
    let cut_sel = build_sketch(
        &mut snapshot,
        DocumentSketchId(2),
        "Cut",
        SketchPlane::xy(),
        &[
            ln([20.0, 20.0], [40.0, 20.0], false),
            ln([40.0, 20.0], [40.0, 40.0], false),
            ln([40.0, 40.0], [20.0, 40.0], false),
            ln([20.0, 40.0], [20.0, 20.0], false),
        ],
    );
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let d1 = SketchPrismDefinition::new(
        DocumentSketchId(1),
        base_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap();
    let tok = history.begin("Base").unwrap();
    let id1 = history
        .edit(&tok, |s, ids| s.create_sketch_prism("Base", d1, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let (bk1, edge) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id1).unwrap();
        let loc = body
            .body_locate_using_point(&history, document, [5.0, 0.0, 2.0], "edge", 0.05)
            .unwrap();
        (
            body.body_reference_key(&history, document)
                .unwrap()
                .to_vec(),
            decode_hex_key(&loc.entity.key),
        )
    };
    let ch_def =
        ChamferDefinition::new(bk1.clone(), vec![edge], DatumLength::Constant(0.2)).unwrap();
    let tok = history.begin("EdgeChamfer").unwrap();
    let ch_id = history
        .edit(&tok, |s, ids| s.create_chamfer("EdgeChamfer", ch_def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let strict = fixed_policy(1e-5);
    {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, strict);
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let ch_status = &res
            .health()
            .iter()
            .find(|h| h.feature == ch_id)
            .unwrap()
            .status;
        let cerr = format!("{ch_status:?}");
        assert!(
            cerr.contains("exceeds maximum")
                && cerr.contains("mm")
                && cerr.contains("edge#")
                && !cerr.contains("[79,"),
            "expected readable mm tolerance failure: {cerr}"
        );
        assert!(
            res.body(ch_id).is_none() && res.body(id1).is_some(),
            "rejected chamfer must not replace or poison the source body"
        );
    }
    history.undo().unwrap();
    let cid = add_box_cut(&mut history, DocumentSketchId(2), cut_sel, bk1);
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, strict);
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let c_status = &res
        .health()
        .iter()
        .find(|h| h.feature == cid)
        .unwrap()
        .status;
    assert_eq!(
        *c_status,
        FeatureEvaluationStatus::Healthy,
        "subsequent cut must succeed on the unpoisoned body"
    );
}
