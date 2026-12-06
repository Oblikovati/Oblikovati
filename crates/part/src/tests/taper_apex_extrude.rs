// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite regression tests for tapered extrusions clamping at a cone/pyramid apex (#4236).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy, PrismSurfaceKind,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        sketch_prism::{
            PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection,
            SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

const DOC: &str = "11111111-2222-3333-4444-555555555556";

fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn add_circle_sketch(
    snapshot: &mut DocumentSnapshot,
    id: u64,
    name: &str,
    plane: SketchPlane,
    radius_cm: f64,
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let base = id * 100;
    let center = SketchEntityId(base + 1);
    let circle = SketchEntityId(base + 2);
    sketch.add_point(center, [0.0, 0.0]).unwrap();
    sketch.add_circle(circle, center, radius_cm).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(id), name, plane, sketch)
        .unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
    SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: circle,
            reversed: false,
        }],
        holes: Vec::new(),
    }
}

fn add_square_sketch(
    snapshot: &mut DocumentSnapshot,
    id: u64,
    name: &str,
    plane: SketchPlane,
    side_cm: f64,
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let h = side_cm * 0.5;
    let pts = [[-h, -h], [h, -h], [h, h], [-h, h]];
    for (i, pos) in pts.iter().enumerate() {
        sketch
            .add_point(SketchEntityId((i + 1) as u64), *pos)
            .unwrap();
    }
    let mut outer = Vec::new();
    for i in 0..4 {
        let a = SketchEntityId((i + 1) as u64);
        let b = SketchEntityId(((i + 1) % 4 + 1) as u64);
        let curve = SketchEntityId(10 + i as u64);
        sketch.add_line(curve, [a, b]).unwrap();
        outer.push(SketchDirectedCurve {
            curve,
            reversed: false,
        });
    }
    snapshot
        .sketches
        .add(DocumentSketchId(id), name, plane, sketch)
        .unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
    SketchPrismSelection {
        outer,
        holes: Vec::new(),
    }
}

fn plane_at_z(z_cm: f64) -> SketchPlane {
    SketchPlane::from_origin_normal([0.0, 0.0, z_cm], [0.0, 0.0, 1.0], Default::default()).unwrap()
}

fn cone_volume(radius_cm: f64, angle_deg: f64) -> f64 {
    let h_apex = radius_cm / angle_deg.to_radians().tan();
    std::f64::consts::PI * radius_cm * radius_cm * h_apex / 3.0
}

#[test]
fn tapered_circle_cut_clamps_at_cone_apex_for_1_9126mm_and_3mm() {
    let document: DocumentGuid = DOC.parse().unwrap();
    for (base_r_cm, cut_r_cm) in [(0.3_f64, 0.19126_f64), (0.5_f64, 0.3_f64)] {
        let mut snapshot = document_snapshot::empty_snapshot();
        let base_sel = add_circle_sketch(&mut snapshot, 1, "Sketch1", SketchPlane::xy(), base_r_cm);
        let cut_sel = add_circle_sketch(&mut snapshot, 2, "Sketch2", plane_at_z(0.8), cut_r_cm);
        let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();

        let base_def = SketchPrismDefinition::new(
            DocumentSketchId(1),
            base_sel,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.8),
            ],
        )
        .unwrap();
        let tok1 = history.begin("Base").unwrap();
        let base_id = history
            .edit(&tok1, |s, ids| s.create_sketch_prism("Base", base_def, ids))
            .unwrap();
        history.commit(&tok1, false).unwrap();

        let base_body_key = {
            let mut evaluator =
                CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
            let eval = history
                .snapshot()
                .evaluate_part_features(&mut evaluator)
                .expect("base cylinder evaluation");
            eval.body(base_id)
                .expect("base body")
                .body_reference_key(&history, document)
                .unwrap()
                .to_vec()
        };

        let taper = DatumAngle::constant((-60.0_f64).to_radians()).unwrap();
        let cut_def = SketchPrismDefinition::new(
            DocumentSketchId(2),
            cut_sel,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.6),
            ],
        )
        .unwrap()
        .with_direction(SketchPrismDirection::Negative)
        .unwrap()
        .with_taper(Some(taper))
        .unwrap()
        .with_boolean_target(PrismBoolean::Cut, base_body_key)
        .unwrap();
        let tok2 = history.begin("TaperedCut").unwrap();
        let cut_id = history
            .edit(&tok2, |s, ids| {
                s.create_sketch_prism("TaperedCut", cut_def, ids)
            })
            .unwrap();
        history.commit(&tok2, false).unwrap();

        let mut evaluator =
            CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let eval = history
            .snapshot()
            .evaluate_part_features(&mut evaluator)
            .expect("tapered cut evaluation");
        let body = eval.body(cut_id).expect("cut body");
        let key = body.body_reference_key(&history, document).unwrap();
        let actual_vol = body
            .physical_properties(&history, document, key)
            .unwrap()
            .geometry
            .volume;
        let cyl_vol = std::f64::consts::PI * base_r_cm * base_r_cm * 0.8;
        let expected_removed = cone_volume(cut_r_cm, 60.0);
        let removed = cyl_vol - actual_vol;
        let rel_err = (removed - expected_removed).abs() / expected_removed;
        assert!(
            rel_err < 1e-3,
            "r={cut_r_cm} cm: removed {removed:.6} cm^3, expected {expected_removed:.6} cm^3 (rel_err={rel_err:.6})"
        );
        let face_keys = body.face_reference_keys(&history, document).unwrap();
        let has_cone = face_keys.iter().any(|fk| {
            matches!(
                body.face_topology(&history, document, fk).unwrap().surface,
                PrismSurfaceKind::Cone
            )
        });
        assert!(has_cone, "expected a conical face in the cut solid");
    }
}

#[test]
fn tapered_boss_and_square_pyramid_clamp_at_apex() {
    let document: DocumentGuid = DOC.parse().unwrap();

    // Circular boss R = 1.9126 mm, depth 6 mm, -60 deg taper => cone of height r / tan(60 deg).
    let mut snapshot = document_snapshot::empty_snapshot();
    let sel = add_circle_sketch(&mut snapshot, 1, "Sketch1", SketchPlane::xy(), 0.19126);
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let taper = DatumAngle::constant((-60.0_f64).to_radians()).unwrap();
    let boss_def = SketchPrismDefinition::new(
        DocumentSketchId(1),
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.6),
        ],
    )
    .unwrap()
    .with_taper(Some(taper))
    .unwrap();
    let tok = history.begin("ConeBoss").unwrap();
    let id = history
        .edit(&tok, |s, ids| {
            s.create_sketch_prism("ConeBoss", boss_def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .expect("cone boss evaluation");
    let body = eval.body(id).expect("cone boss body");
    let key = body.body_reference_key(&history, document).unwrap();
    let actual_vol = body
        .physical_properties(&history, document, key)
        .unwrap()
        .geometry
        .volume;
    let expected_vol = cone_volume(0.19126, 60.0);
    let rel_err = (actual_vol - expected_vol).abs() / expected_vol;
    assert!(
        rel_err < 1e-3,
        "cone boss volume: got {actual_vol:.6} cm^3, expected {expected_vol:.6} cm^3"
    );

    // Square pyramid 4 mm x 4 mm, depth 6 mm, -60 deg taper => pyramid of height 2 mm / tan(60 deg).
    let mut sq_snap = document_snapshot::empty_snapshot();
    let sq_sel = add_square_sketch(&mut sq_snap, 1, "Sketch1", SketchPlane::xy(), 0.4);
    let mut sq_hist = DocumentEditHistory::new(sq_snap, RecipeIdAllocator::default()).unwrap();
    let pyr_def = SketchPrismDefinition::new(
        DocumentSketchId(1),
        sq_sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.6),
        ],
    )
    .unwrap()
    .with_taper(Some(taper))
    .unwrap();
    let tok_sq = sq_hist.begin("PyramidBoss").unwrap();
    let sq_id = sq_hist
        .edit(&tok_sq, |s, ids| {
            s.create_sketch_prism("PyramidBoss", pyr_def, ids)
        })
        .unwrap();
    sq_hist.commit(&tok_sq, false).unwrap();

    let mut sq_eval = CertifiedNamedSolidEvaluator::with_policy(&sq_hist, document, resolution());
    let sq_res = sq_hist
        .snapshot()
        .evaluate_part_features(&mut sq_eval)
        .expect("pyramid boss evaluation");
    let sq_body = sq_res.body(sq_id).expect("pyramid body");
    let sq_key = sq_body.body_reference_key(&sq_hist, document).unwrap();
    let sq_vol = sq_body
        .physical_properties(&sq_hist, document, sq_key)
        .unwrap()
        .geometry
        .volume;
    let h_pyr = 0.2 / 60.0_f64.to_radians().tan();
    let expected_pyr = 0.4 * 0.4 * h_pyr / 3.0;
    let pyr_err = (sq_vol - expected_pyr).abs() / expected_pyr;
    assert!(
        pyr_err < 1e-3,
        "pyramid boss volume: got {sq_vol:.6} cm^3, expected {expected_pyr:.6} cm^3"
    );
}
