// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for tangent-chain short-edge fillets and readable blend diagnostics (#4234).
use crate::tests::connecting_rod_draft::fixture;
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
#[path = "connecting_rod_fillet/hex_cone_seam_fillet.rs"]
mod hex_cone_seam_fillet;
#[path = "connecting_rod_fillet/rod_setup.rs"]
mod rod_setup;
#[path = "connecting_rod_fillet/tolerance_budget.rs"]
mod tolerance_budget;

use crate::tests::harness::oblikovati_martensite::CertifiedNamedSolidEvaluator;
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus, FeatureId,
        chamfer::ChamferDefinition,
        fillet::FilletDefinition,
        sketch_prism::{PrismBoolean, SketchPrismDefinition},
        work_geometry::DatumLength,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::SketchPlane,
};
use fixture::{build_sketch, empty_snapshot, ln};
use rod_setup::{arc_dir, build_rod_through_estrusione6, resolution};

const DOC_STR: &str = "11111111-2222-3333-4444-555555555555";

fn find_nearest_edge(
    body: &crate::tests::harness::oblikovati_martensite::NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    target_cm: [f64; 3],
) -> Vec<u8> {
    let mut best: Option<(f64, Vec<u8>)> = None;
    for key in body.edge_reference_keys(history, document).unwrap() {
        let Ok(segs) = body.edge_display_segments(history, document, &key, 0.01) else {
            continue;
        };
        if segs.is_empty() {
            continue;
        }
        let mid = segs[segs.len() / 2];
        let m = [
            (mid[0][0] + mid[1][0]) * 0.5,
            (mid[0][1] + mid[1][1]) * 0.5,
            (mid[0][2] + mid[1][2]) * 0.5,
        ];
        let d = ((m[0] - target_cm[0]).powi(2)
            + (m[1] - target_cm[1]).powi(2)
            + (m[2] - target_cm[2]).powi(2))
        .sqrt();
        if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
            best = Some((d, key));
        }
    }
    best.unwrap().1
}

fn feature_error(history: &DocumentEditHistory, document: DocumentGuid, fid: FeatureId) -> String {
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    match res.health().iter().find(|h| h.feature == fid) {
        Some(rec) => match &rec.status {
            FeatureEvaluationStatus::Failed(e) => format!("{e:?}"),
            other => format!("{other:?}"),
        },
        None => "missing health record".into(),
    }
}

#[test]
fn short_edge_tangent_chain_fillets_with_radius_larger_than_edge() {
    let document: DocumentGuid = DOC_STR.parse().unwrap();
    let mut snapshot = empty_snapshot();
    let outer_sel = build_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Block",
        SketchPlane::xy(),
        &[
            ln([0.0, 0.0], [120.0, 0.0], false),
            ln([120.0, 0.0], [120.0, 100.0], false),
            ln([120.0, 100.0], [0.0, 100.0], false),
            ln([0.0, 100.0], [0.0, 0.0], false),
        ],
    );
    let boss_sel = build_sketch(
        &mut snapshot,
        DocumentSketchId(2),
        "Boss",
        SketchPlane::new(
            [0.0, 0.0, 3.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            Default::default(),
        )
        .unwrap(),
        &[
            ln([40.0, 30.0], [43.0, 30.0], false),
            arc_dir([43.0, 50.0], [43.0, 30.0], [43.0, 70.0], true, false),
            ln([43.0, 70.0], [40.0, 70.0], false),
            arc_dir([40.0, 50.0], [40.0, 70.0], [40.0, 30.0], true, false),
        ],
    );
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let def1 = SketchPrismDefinition::new(
        DocumentSketchId(1),
        outer_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(3.0),
        ],
    )
    .unwrap();
    let tok = history.begin("Base").unwrap();
    let id1 = history
        .edit(&tok, |snap, ids| {
            snap.create_sketch_prism("Base", def1, ids)
        })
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
    let def2 = SketchPrismDefinition::new(
        DocumentSketchId(2),
        boss_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(3.0),
        ],
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Join, bk1)
    .unwrap();
    let tok = history.begin("Boss").unwrap();
    let id2 = history
        .edit(&tok, |snap, ids| {
            snap.create_sketch_prism("Boss", def2, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let (bk2, short_edge, chain, base_vol) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id2).unwrap();
        let bk2 = body
            .body_reference_key(&history, document)
            .unwrap()
            .to_vec();
        let base_vol = body
            .physical_properties(&history, document, &bk2)
            .unwrap()
            .geometry
            .volume;
        let short_edge = find_nearest_edge(body, &history, document, [4.15, 3.0, 3.0]);
        let chain = body
            .tangent_edge_chain(&history, document, &short_edge)
            .unwrap();
        (bk2, short_edge, chain, base_vol)
    };
    assert_eq!(chain.len(), 4, "expected 4-edge G1 tangent chain");

    let def = FilletDefinition::new(bk2.clone(), chain, DatumLength::Constant(1.0)).unwrap();
    let tok = history.begin("Fillet10mm").unwrap();
    let fid = history
        .edit(&tok, |snap, ids| snap.create_fillet("Fillet10mm", def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let filleted = res
        .body(fid)
        .expect("10 mm fillet on 3 mm tangent-chain edge must succeed");
    let vol = filleted
        .physical_properties(
            &history,
            document,
            filleted.body_reference_key(&history, document).unwrap(),
        )
        .unwrap()
        .geometry
        .volume;
    assert!(
        vol > base_vol + 2.0,
        "concave 10 mm fillet should add material (base={base_vol:.3}, got={vol:.3})"
    );

    // AC2: Oversized fillet and chamfer report readable limiting edge#N in mm with zero raw bytes.
    history.undo().unwrap();
    let bad_fillet = FilletDefinition::new(
        bk2.clone(),
        vec![short_edge.clone()],
        DatumLength::Constant(50.0),
    )
    .unwrap();
    let tok = history.begin("BadFillet").unwrap();
    let bfid = history
        .edit(&tok, |snap, ids| {
            snap.create_fillet("BadFillet", bad_fillet, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let ferr = feature_error(&history, document, bfid);
    assert!(
        ferr.contains("edge#"),
        "fillet error must name limiting edge#N: {ferr}"
    );
    assert!(
        ferr.contains("mm"),
        "fillet error must report mm coordinates: {ferr}"
    );
    assert!(
        !ferr.contains("[79,"),
        "fillet error must not contain raw bytes: {ferr}"
    );

    history.undo().unwrap();
    let bad_chamfer =
        ChamferDefinition::new(bk2, vec![short_edge], DatumLength::Constant(50.0)).unwrap();
    let tok = history.begin("BadChamfer").unwrap();
    let bcid = history
        .edit(&tok, |snap, ids| {
            snap.create_chamfer("BadChamfer", bad_chamfer, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let cerr = feature_error(&history, document, bcid);
    assert!(
        cerr.contains("edge#"),
        "chamfer error must name limiting edge#N: {cerr}"
    );
    assert!(
        cerr.contains("mm"),
        "chamfer error must report mm coordinates: {cerr}"
    );
    assert!(
        !cerr.contains("[79,"),
        "chamfer error must not contain raw bytes: {cerr}"
    );
}

#[test]
fn connecting_rod_blend_failures_report_limiting_edges_without_raw_bytes() {
    let (mut history, document, id8, bk) = build_rod_through_estrusione6();
    let r1_edges = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id8).unwrap();
        [
            [0.625, 2.51, -3.25915],
            [0.625, -2.51, -3.25915],
            [-0.625, -2.51, -3.25915],
            [-0.625, 2.51, -3.25915],
        ]
        .into_iter()
        .map(|p| find_nearest_edge(body, &history, document, p))
        .collect::<Vec<_>>()
    };

    let def = FilletDefinition::new(bk, r1_edges, DatumLength::Constant(10.0)).unwrap();
    let tok = history.begin("Raccordo1").unwrap();
    let fid = history
        .edit(&tok, |snap, ids| snap.create_fillet("Raccordo1", def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let err = feature_error(&history, document, fid);
    assert!(
        err.contains("edge#") || err.contains("limiting vertex"),
        "Raccordo1 diagnostic must name limiting edge#N or limiting vertex: {err}"
    );
    assert!(
        err.contains("mm"),
        "Raccordo1 diagnostic must report mm coordinates: {err}"
    );
    assert!(
        !err.contains("[79,"),
        "Raccordo1 diagnostic must not contain raw bytes: {err}"
    );
}

#[test]
fn body_locate_using_point_skips_cylinder_seam_edge_for_chamfer() {
    let document: DocumentGuid = DOC_STR.parse().unwrap();
    let mut snapshot = empty_snapshot();
    let sketch_id = DocumentSketchId(1);
    let mut sketch = crate::tests::harness::oblikovati_model::sketch::Sketch2D::default();
    let c = crate::tests::harness::oblikovati_model::sketch::SketchEntityId(1);
    let cir = crate::tests::harness::oblikovati_model::sketch::SketchEntityId(2);
    sketch.add_point(c, [0.0, 0.0]).unwrap();
    sketch.add_circle(cir, c, 1.17).unwrap();
    snapshot
        .sketches
        .add(sketch_id, "Cyl", SketchPlane::xy(), sketch)
        .unwrap();
    snapshot.sketches = snapshot
        .solve_document_sketches(Default::default(), || false)
        .candidate;
    let sel =
        crate::tests::harness::oblikovati_model::feature::sketch_prism::SketchPrismSelection {
            outer: vec![
            crate::tests::harness::oblikovati_model::feature::sketch_prism::SketchDirectedCurve {
                curve: cir,
                reversed: false,
            },
        ],
            holes: Vec::new(),
        };
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let def = SketchPrismDefinition::new(
        sketch_id,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap();
    let tok = history.begin("Cyl").unwrap();
    let id1 = history
        .edit(&tok, |snap, ids| snap.create_sketch_prism("Cyl", def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Probe at (1.17, 0.0, 2.0) cm — exact intersection of cylinder UV seam and top rim circle.
    let (bk, edge_key, base_vol) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id1).unwrap();
        let bk = body
            .body_reference_key(&history, document)
            .unwrap()
            .to_vec();
        let base_vol = body
            .physical_properties(&history, document, &bk)
            .unwrap()
            .geometry
            .volume;
        let loc = body
            .body_locate_using_point(&history, document, [1.17, 0.0, 2.0], "edge", 0.05)
            .unwrap();
        assert!(loc.found, "expected circular rim edge at seam intersection");
        let bytes = (0..loc.entity.key.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&loc.entity.key[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        (bk, bytes, base_vol)
    };

    let ch_def = ChamferDefinition::new(bk, vec![edge_key], DatumLength::Constant(0.03)).unwrap();
    let tok = history.begin("Smusso3Rim").unwrap();
    let cid = history
        .edit(&tok, |snap, ids| {
            snap.create_chamfer("Smusso3Rim", ch_def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let chamfered = res
        .body(cid)
        .expect("chamfer on rim edge located at cylinder seam intersection must succeed");
    let vol = chamfered
        .physical_properties(
            &history,
            document,
            chamfered.body_reference_key(&history, document).unwrap(),
        )
        .unwrap()
        .geometry
        .volume;
    assert!(
        vol < base_vol - 1e-4,
        "chamfer should remove material (base={base_vol:.5}, got={vol:.5})"
    );
}
