// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4361 (thin-feature Extrude & Revolve) and #4362 (Combine wire).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    oblikovati_martensite::{
        CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
        certified_sketch_regions_with_policy, discover_open_sketch_chains,
    },
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{
            FeatureEvaluationStatus,
            sketch_prism::SketchPrismDefinition,
            sketch_revolve::SketchRevolveDefinition,
            thin_feature::{ThinFeatureDirection, ThinFeatureSpec},
            work_geometry::{DatumAngle, DatumLength},
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};
use std::f64::consts::PI;

fn doc_guid() -> DocumentGuid {
    DocumentGuid::from_bytes([0x43; 16])
}

pub(crate) fn policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-6,
            sew: 1e-6,
            angular: 1e-9,
            display_chordal: 0.01,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 10.0,
        minimum_size: 1.0,
    }
}

pub(crate) fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

pub(crate) fn add_polyline_mm(
    sketch: &mut Sketch2D,
    next_id: &mut u64,
    pts: &[[f64; 2]],
    closed: bool,
) -> Vec<SketchEntityId> {
    let mut pids = Vec::with_capacity(pts.len());
    for &[x, y] in pts {
        let pid = SketchEntityId(*next_id);
        *next_id += 1;
        sketch.add_point(pid, [x / 10.0, y / 10.0]).unwrap();
        pids.push(pid);
    }
    let count = if closed { pts.len() } else { pts.len() - 1 };
    let mut lines = Vec::with_capacity(count);
    for i in 0..count {
        let lid = SketchEntityId(*next_id);
        *next_id += 1;
        sketch
            .add_line(lid, [pids[i], pids[(i + 1) % pids.len()]])
            .unwrap();
        lines.push(lid);
    }
    lines
}

pub(crate) fn eval_single_body_volume_mm3(history: &DocumentEditHistory) -> f64 {
    let guid = doc_guid();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(history, guid, policy());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    for rec in eval.health() {
        assert_eq!(
            rec.status,
            FeatureEvaluationStatus::Healthy,
            "feature {:?} not healthy: {:?}",
            rec.feature,
            rec.status
        );
    }
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1, "expected 1 solid body");
    bodies[0].volume(history, guid).unwrap() * 1000.0
}

pub(crate) fn assert_close(actual: f64, expected: f64, label: &str) {
    let rel = (actual - expected).abs() / expected.abs().max(1.0);
    assert!(
        rel < 1e-4,
        "{label}: actual={actual:.4} mm³, expected={expected:.4} mm³ (rel={rel:.6})"
    );
}

fn history_with_sketch(sketch: Sketch2D) -> (DocumentEditHistory, DocumentSketchId) {
    let mut snapshot = DocumentSnapshot::default();
    let sk_id = DocumentSketchId(1);
    snapshot
        .sketches
        .add(sk_id, "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    solve(&mut snapshot);
    let history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(200), &[1]).unwrap(),
    )
    .unwrap();
    (history, sk_id)
}

#[test]
fn thin_extrude_open_l_profile_one_side_mid_plane_two_sides_exact_volumes() {
    let cases = [
        (ThinFeatureDirection::OneSide, 4.0, None, 5280.0, "one-side"),
        (
            ThinFeatureDirection::MidPlane,
            4.0,
            None,
            5600.0,
            "mid-plane",
        ),
        (
            ThinFeatureDirection::TwoSides,
            4.0,
            Some(2.0),
            8160.0,
            "two-sides",
        ),
    ];
    for (direction, t1_mm, t2_mm, expected_mm3, label) in cases {
        let mut sketch = Sketch2D::default();
        let mut nid = 10u64;
        add_polyline_mm(
            &mut sketch,
            &mut nid,
            &[[0.0, 0.0], [40.0, 0.0], [40.0, 30.0]],
            false,
        );
        let chains = discover_open_sketch_chains(&sketch, None);
        assert_eq!(chains.len(), 1, "{label}: expected 1 open chain");
        let (mut history, sk_id) = history_with_sketch(sketch);
        let thin = ThinFeatureSpec {
            thickness: DatumLength::Constant(t1_mm / 10.0),
            direction,
            thickness2: t2_mm.map(|v| DatumLength::Constant(v / 10.0)),
        };
        let def = SketchPrismDefinition::new(
            sk_id,
            chains[0].clone(),
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(2.0),
            ],
        )
        .unwrap()
        .with_thin_feature(Some(thin))
        .unwrap();
        let recipe = def.recipe();
        let restored = SketchPrismDefinition::from_recipe(&recipe).unwrap();
        assert_eq!(def, restored, "{label}: recipe round-trip");
        let token = history.begin("ThinExtrude").unwrap();
        history
            .edit(&token, |snap, ids| {
                snap.create_sketch_prism("ThinExtrude", def.clone(), ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        let vol = eval_single_body_volume_mm3(&history);
        assert_close(vol, expected_mm3, label);
    }
}

#[test]
fn thin_extrude_closed_rectangle_and_circle_exact_volumes() {
    for (dir, expected_rect_mm3, expected_circ_mm3) in [
        (ThinFeatureDirection::OneSide, 2160.0, 880.0 * PI),
        (ThinFeatureDirection::MidPlane, 2000.0, 800.0 * PI),
    ] {
        let mut sketch = Sketch2D::default();
        let mut nid = 10u64;
        add_polyline_mm(
            &mut sketch,
            &mut nid,
            &[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]],
            true,
        );
        let (mut history, sk_id) = history_with_sketch(sketch);
        let regions =
            certified_sketch_regions_with_policy(history.snapshot(), sk_id, policy()).unwrap();
        let def = SketchPrismDefinition::new(
            sk_id,
            regions[0].selection(),
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(1.0),
            ],
        )
        .unwrap()
        .with_thin_feature(Some(ThinFeatureSpec {
            thickness: DatumLength::Constant(0.2),
            direction: dir,
            thickness2: None,
        }))
        .unwrap();
        let token = history.begin("ThinRect").unwrap();
        history
            .edit(&token, |snap, ids| {
                snap.create_sketch_prism("ThinRect", def.clone(), ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        assert_close(
            eval_single_body_volume_mm3(&history),
            expected_rect_mm3,
            "thin rect",
        );

        let mut sketch = Sketch2D::default();
        sketch.add_point(SketchEntityId(10), [0.0, 0.0]).unwrap();
        sketch
            .add_circle(SketchEntityId(11), SketchEntityId(10), 1.0)
            .unwrap();
        let (mut history, sk_id) = history_with_sketch(sketch);
        let regions =
            certified_sketch_regions_with_policy(history.snapshot(), sk_id, policy()).unwrap();
        let def = SketchPrismDefinition::new(
            sk_id,
            regions[0].selection(),
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(2.0),
            ],
        )
        .unwrap()
        .with_thin_feature(Some(ThinFeatureSpec {
            thickness: DatumLength::Constant(0.2),
            direction: dir,
            thickness2: None,
        }))
        .unwrap();
        let token = history.begin("ThinCirc").unwrap();
        history
            .edit(&token, |snap, ids| {
                snap.create_sketch_prism("ThinCirc", def.clone(), ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        assert_close(
            eval_single_body_volume_mm3(&history),
            expected_circ_mm3,
            "thin circ",
        );
    }
}

#[test]
fn thin_revolve_open_l_and_closed_rect_exact_volumes() {
    let mut sketch = Sketch2D::default();
    let mut nid = 10u64;
    add_polyline_mm(
        &mut sketch,
        &mut nid,
        &[[10.0, 0.0], [20.0, 0.0], [20.0, 15.0]],
        false,
    );
    let axis = add_polyline_mm(&mut sketch, &mut nid, &[[0.0, 0.0], [0.0, 50.0]], false)[0];
    sketch.set_curve_construction(&[axis], true).unwrap();
    let chains = discover_open_sketch_chains(&sketch, None);
    assert_eq!(chains.len(), 1);
    let (mut history, sk_id) = history_with_sketch(sketch);
    let def = SketchRevolveDefinition::new(
        sk_id,
        chains[0].clone(),
        DatumAngle::constant(std::f64::consts::TAU).unwrap(),
    )
    .unwrap()
    .with_axis(axis)
    .unwrap()
    .with_full_turn()
    .with_thin_feature(Some(ThinFeatureSpec {
        thickness: DatumLength::Constant(0.2),
        direction: ThinFeatureDirection::MidPlane,
        thickness2: None,
    }))
    .unwrap();
    let recipe = def.recipe();
    assert_eq!(def, SketchRevolveDefinition::from_recipe(&recipe).unwrap());
    let token = history.begin("ThinRevOpen").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_revolve("ThinRevOpen", def.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    assert_close(
        eval_single_body_volume_mm3(&history),
        1802.0 * PI,
        "thin revolve open L",
    );

    let mut sketch = Sketch2D::default();
    let mut nid = 10u64;
    add_polyline_mm(
        &mut sketch,
        &mut nid,
        &[[10.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0]],
        true,
    );
    let axis = add_polyline_mm(&mut sketch, &mut nid, &[[0.0, 0.0], [0.0, 50.0]], false)[0];
    sketch.set_curve_construction(&[axis], true).unwrap();
    let (mut history, sk_id) = history_with_sketch(sketch);
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), sk_id, policy()).unwrap();
    let def = SketchRevolveDefinition::new(
        sk_id,
        regions[0].selection(),
        DatumAngle::constant(std::f64::consts::TAU).unwrap(),
    )
    .unwrap()
    .with_axis(axis)
    .unwrap()
    .with_full_turn()
    .with_thin_feature(Some(ThinFeatureSpec {
        thickness: DatumLength::Constant(0.2),
        direction: ThinFeatureDirection::MidPlane,
        thickness2: None,
    }))
    .unwrap();
    let token = history.begin("ThinRevClosed").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_revolve("ThinRevClosed", def.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    assert_close(
        eval_single_body_volume_mm3(&history),
        2400.0 * PI,
        "thin revolve closed rect",
    );
}

#[test]
fn thin_feature_rejects_non_positive_thickness() {
    for bad in [0.0, -0.5, f64::NAN] {
        let spec = ThinFeatureSpec {
            thickness: DatumLength::Constant(bad),
            direction: ThinFeatureDirection::OneSide,
            thickness2: None,
        };
        let err = spec.validate_sources().unwrap_err();
        assert!(
            err.contains("thinThickness") && err.contains("positive"),
            "unexpected error: {err}"
        );
    }
}

#[test]
fn thin_extrude_closed_profile_with_hole_declines_explicitly() {
    let mut sketch = Sketch2D::default();
    let mut nid = 10u64;
    add_polyline_mm(
        &mut sketch,
        &mut nid,
        &[[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]],
        true,
    );
    sketch.add_point(SketchEntityId(50), [2.0, 2.0]).unwrap();
    sketch
        .add_circle(SketchEntityId(51), SketchEntityId(50), 0.5)
        .unwrap();
    let (mut history, sk_id) = history_with_sketch(sketch);
    let regions =
        certified_sketch_regions_with_policy(history.snapshot(), sk_id, policy()).unwrap();
    let annular = regions
        .iter()
        .find(|r| !r.selection().holes.is_empty())
        .expect("expected outer region with interior hole");
    let def = SketchPrismDefinition::new(
        sk_id,
        annular.selection(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_thin_feature(Some(ThinFeatureSpec {
        thickness: DatumLength::Constant(0.2),
        direction: ThinFeatureDirection::OneSide,
        thickness2: None,
    }))
    .unwrap();
    let token = history.begin("ThinHoleDecline").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("ThinHoleDecline", def.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, doc_guid(), policy());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let rec = eval
        .health()
        .first()
        .expect("expected feature health record");
    assert_ne!(rec.status, FeatureEvaluationStatus::Healthy);
    let diag = format!("{:?}", rec.status);
    assert!(
        diag.contains("interior hole"),
        "expected explicit interior-hole decline, got: {diag}"
    );
}

#[test]
fn thin_extrude_open_spline_chain_produces_valid_solid() {
    let mut sketch = Sketch2D::default();
    let pts = [[0.0, 0.0], [1.5, 1.0], [3.0, 0.0]];
    for (i, pos) in pts.iter().enumerate() {
        let id = SketchEntityId((i + 1) as u64);
        sketch.add_point(id, *pos).unwrap();
        sketch.add_fix_constraint(100 + id.0, id, *pos).unwrap();
    }
    sketch
        .add_control_spline(
            20,
            vec![SketchEntityId(1), SketchEntityId(2), SketchEntityId(3)],
            false,
        )
        .unwrap();
    let chains = discover_open_sketch_chains(&sketch, None);
    assert_eq!(chains.len(), 1, "expected 1 open spline chain");
    let (mut history, sk_id) = history_with_sketch(sketch);
    let def = SketchPrismDefinition::new(
        sk_id,
        chains[0].clone(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_thin_feature(Some(ThinFeatureSpec {
        thickness: DatumLength::Constant(0.2),
        direction: ThinFeatureDirection::MidPlane,
        thickness2: None,
    }))
    .unwrap();
    let token = history.begin("ThinSpline").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("ThinSpline", def.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let vol_mm3 = eval_single_body_volume_mm3(&history);
    // Chord is 30 mm, quadratic Bezier length ~32.5 mm, t=2 mm, h=10 mm -> ~650 mm³.
    assert!(
        (600.0..=720.0).contains(&vol_mm3),
        "thin spline extrude volume {vol_mm3:.2} mm³ outside expected range 600..=720"
    );
}
