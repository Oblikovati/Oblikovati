// SPDX-License-Identifier: GPL-2.0-only
//! Performance and accuracy regression tests for multi-turn coils (#4366).
use std::time::{Duration, Instant};

use crate::kernel::{BodyPresentationSource, PrismMeshOptions};
use crate::tests::harness::document_snapshot;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
    named_solid_part_properties,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        sketch_coil::{
            CoilAxisSource, CoilHandedness, CoilMethod, SketchCoilDefinition, SketchCoilRecipe,
        },
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        work_axis::WorkAxisReference,
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

const DOC: &str = "11111111-2222-3333-4444-555555555555";
const SKETCH_ID: DocumentSketchId = DocumentSketchId(1);
const CIRCLE_ID: SketchEntityId = SketchEntityId(3);
const DISPLAY_MESH: PrismMeshOptions = PrismMeshOptions {
    chord_error: 0.002,
    angular_error: 0.1,
};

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

fn xz_circle_snapshot(
    major_r_cm: f64,
    profile_r_cm: f64,
) -> (DocumentSnapshot, SketchPrismSelection) {
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    sketch
        .add_point(SketchEntityId(2), [major_r_cm, 0.0])
        .unwrap();
    sketch
        .add_circle(CIRCLE_ID, SketchEntityId(2), profile_r_cm)
        .unwrap();
    snapshot
        .sketches
        .add(SKETCH_ID, "Sketch1", SketchPlane::xz(), sketch)
        .unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
    let selection = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: CIRCLE_ID,
            reversed: false,
        }],
        holes: Vec::new(),
    };
    (snapshot, selection)
}

fn build_coil_history(
    name: &str,
    r_cm: f64,
    d_cm: f64,
    p_cm: f64,
    revs: f64,
) -> (DocumentEditHistory, crate::feature::FeatureId) {
    let (snapshot, selection) = xz_circle_snapshot(d_cm, r_cm);
    let def = SketchCoilDefinition::from_recipe(&SketchCoilRecipe {
        version: 1,
        sketch: SKETCH_ID,
        selection,
        axis: CoilAxisSource::WorkAxis(WorkAxisReference::OriginZ),
        axis_reversed: false,
        method: CoilMethod::PitchAndRevolution,
        pitch: Some(DatumLength::Constant(p_cm)),
        revolutions: Some(revs),
        height: None,
        taper: DatumAngle::constant(0.0).unwrap(),
        handedness: CoilHandedness::Right,
        start_end: None,
        end_end: None,
        boolean_target: None,
    })
    .unwrap();
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let token = history.begin(name).unwrap();
    let feature = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_coil("Coil1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    (history, feature)
}

fn verify_coil_case(name: &str, r_mm: f64, d_mm: f64, p_mm: f64, revs: f64) {
    let (r_cm, d_cm, p_cm) = (r_mm * 0.1, d_mm * 0.1, p_mm * 0.1);
    let document: DocumentGuid = DOC.parse().unwrap();
    let (history, feature) = build_coil_history(name, r_cm, d_cm, p_cm, revs);
    let t_eval = Instant::now();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let evaluation = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    let eval_dt = t_eval.elapsed();
    let body = evaluation
        .body(feature)
        .unwrap_or_else(|| panic!("{name}: coil failed: {:?}", evaluation.health()));
    let key = body.body_reference_key(&history, document).unwrap();

    let t_first = Instant::now();
    let first = named_solid_part_properties(&history, document, [body])
        .unwrap()
        .expect("first part properties");
    let first_dt = t_first.elapsed();

    let t_second = Instant::now();
    let second = named_solid_part_properties(&history, document, [body])
        .unwrap()
        .expect("second part properties");
    let second_dt = t_second.elapsed();

    let t_body = Instant::now();
    let body_props = body.physical_properties(&history, document, key).unwrap();
    let body_dt = t_body.elapsed();

    let t_mesh = Instant::now();
    let tris = body.body_face_display_triangles(DISPLAY_MESH).unwrap();
    let mesh_dt = t_mesh.elapsed();
    let tri_count: usize = tris.iter().map(Vec::len).sum();

    let expected_vol = std::f64::consts::TAU * d_cm * std::f64::consts::PI * r_cm * r_cm * revs;
    let rel_err = (first.geometry.volume - expected_vol).abs() / expected_vol;
    eprintln!(
        "{name}: eval={:.1}ms, props1={:.1}ms, props2={:.2}ms, body={:.2}ms, mesh={:.1}ms ({tri_count} tris), rel_vol={rel_err:.2e}",
        eval_dt.as_secs_f64() * 1000.0,
        first_dt.as_secs_f64() * 1000.0,
        second_dt.as_secs_f64() * 1000.0,
        body_dt.as_secs_f64() * 1000.0,
        mesh_dt.as_secs_f64() * 1000.0,
    );
    assert_eq!(first, second);
    assert_eq!(first, body_props);
    assert!(rel_err < 1e-4, "{name}: relative volume error {rel_err}");
    assert!(
        second_dt < Duration::from_millis(10),
        "{name}: cached part properties took {second_dt:?}"
    );
    assert!(
        body_dt < Duration::from_millis(10),
        "{name}: cached body properties took {body_dt:?}"
    );
    assert!(
        tri_count < 60_000,
        "{name}: display mesh triangle count {tri_count} exceeded bound"
    );
}

#[test]
fn coil_multiturn_perf_and_accuracy_4366() {
    let cases = [
        ("r0.3_d2.4_p1_rev6", 0.3, 2.4, 1.0, 6.0),
        ("r0.8_d5.7_p4_rev9.5", 0.8, 5.7, 4.0, 9.5),
        ("r1.0_d5.0_p2.4_rev5", 1.0, 5.0, 2.4, 5.0),
    ];
    for (name, r_mm, d_mm, p_mm, revs) in cases {
        verify_coil_case(name, r_mm, d_mm, p_mm, revs);
    }
}

#[test]
fn compose_body_properties_matches_integrate_system_4366() {
    let document: DocumentGuid = DOC.parse().unwrap();
    let (h1, f1) = build_coil_history("c1", 0.03, 0.24, 0.1, 2.0);
    let (h2, f2) = build_coil_history("c2", 0.05, 0.50, 0.2, 2.0);
    let mut e1 = CertifiedNamedSolidEvaluator::with_policy(&h1, document, resolution());
    let mut e2 = CertifiedNamedSolidEvaluator::with_policy(&h2, document, resolution());
    let p1 = h1.snapshot().evaluate_part_features(&mut e1).unwrap();
    let p2 = h2.snapshot().evaluate_part_features(&mut e2).unwrap();
    let b1 = p1.body(f1).unwrap();
    let b2 = p2.body(f2).unwrap();
    let s1 = b1.native_shape(&h1, document).unwrap();
    let s2 = b2.native_shape(&h2, document).unwrap();
    let direct = crate::kernel::analytic_body::integrate_system([s1, s2])
        .unwrap()
        .unwrap();
    let k1 = b1.body_reference_key(&h1, document).unwrap();
    let k2 = b2.body_reference_key(&h2, document).unwrap();
    let a1 = b1.physical_properties(&h1, document, k1).unwrap();
    let a2 = b2.physical_properties(&h2, document, k2).unwrap();
    let composed = crate::kernel::analytic_body::compose_body_properties(&[a1, a2])
        .unwrap()
        .unwrap();
    assert!((composed.geometry.volume - direct.geometry.volume).abs() < 1e-12);
    assert!((composed.area - direct.area).abs() < 1e-12);
    for (c, d) in composed
        .geometry
        .centroid
        .into_iter()
        .zip(direct.geometry.centroid)
    {
        assert!((c - d).abs() < 1e-12, "centroid mismatch: {c} vs {d}");
    }
    for (c, d) in composed
        .principal_moments
        .into_iter()
        .zip(direct.principal_moments)
    {
        assert!(
            (c - d).abs() < 1e-10,
            "principal moment mismatch: {c} vs {d}"
        );
    }
}
