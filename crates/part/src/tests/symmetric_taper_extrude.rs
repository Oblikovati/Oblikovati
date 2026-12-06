// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite unit tests for symmetric (mid-plane) tapered extrusions (#4231).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection, SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

const DOC: &str = "11111111-2222-3333-4444-555555555555";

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

fn rect_sketch(width_cm: f64, height_cm: f64) -> (DocumentSnapshot, SketchPrismSelection) {
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    let hw = width_cm * 0.5;
    let hh = height_cm * 0.5;
    let pts = [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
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
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
    (
        snapshot,
        SketchPrismSelection {
            outer,
            holes: Vec::new(),
        },
    )
}

fn evaluate_volume(
    snapshot: DocumentSnapshot,
    definition: SketchPrismDefinition,
) -> Result<f64, String> {
    let document: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let token = history.begin("Extrusion1").unwrap();
    let id = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("Extrusion1", definition, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let result = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .map_err(|cause| cause.to_string())?;
    let Some(body) = result.body(id) else {
        let diag = result
            .health()
            .iter()
            .find(|rec| rec.feature == id)
            .map(|rec| format!("{:?}", rec.status))
            .unwrap_or_else(|| "missing body".to_string());
        return Err(diag);
    };
    let key = body.body_reference_key(&history, document)?;
    let props = body.physical_properties(&history, document, key)?;
    Ok(props.geometry.volume)
}

#[test]
fn symmetric_tapered_prism_matches_two_single_direction_halves() {
    let (snapshot, selection) = rect_sketch(4.0, 2.0);
    for angle_deg in [4.0_f64, -4.0_f64] {
        let taper = DatumAngle::constant(angle_deg.to_radians()).unwrap();
        let sym_def = SketchPrismDefinition::new(
            DocumentSketchId(1),
            selection.clone(),
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(1.94),
            ],
        )
        .unwrap()
        .with_direction(SketchPrismDirection::Symmetric)
        .unwrap()
        .with_taper(Some(taper))
        .unwrap();
        let sym_vol = evaluate_volume(snapshot.clone(), sym_def).expect("symmetric tapered prism");

        let pos_def = SketchPrismDefinition::new(
            DocumentSketchId(1),
            selection.clone(),
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.97),
            ],
        )
        .unwrap()
        .with_direction(SketchPrismDirection::Positive)
        .unwrap()
        .with_taper(Some(taper))
        .unwrap();
        let pos_vol = evaluate_volume(snapshot.clone(), pos_def).expect("positive half");

        let neg_def = SketchPrismDefinition::new(
            DocumentSketchId(1),
            selection.clone(),
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.97),
            ],
        )
        .unwrap()
        .with_direction(SketchPrismDirection::Negative)
        .unwrap()
        .with_taper(Some(taper))
        .unwrap();
        let neg_vol = evaluate_volume(snapshot.clone(), neg_def).expect("negative half");

        let expected = pos_vol + neg_vol;
        let rel_err = (sym_vol - expected).abs() / expected;
        assert!(
            rel_err < 1e-4,
            "taper {angle_deg} deg: sym_vol={sym_vol:.6}, expected={expected:.6}, rel_err={rel_err:.6}"
        );
    }
}

#[test]
fn collapsing_symmetric_taper_reports_distance_and_angle() {
    // Non-square rectangle collapses to a ridge rather than a single pyramid apex.
    let (snapshot, selection) = rect_sketch(1.0, 2.0);
    let taper = DatumAngle::constant((-45.0_f64).to_radians()).unwrap();
    let def = SketchPrismDefinition::new(
        DocumentSketchId(1),
        selection,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap()
    .with_direction(SketchPrismDirection::Symmetric)
    .unwrap()
    .with_taper(Some(taper))
    .unwrap();
    let err = evaluate_volume(snapshot, def).expect_err("collapsing taper must fail");
    assert!(
        err.contains("20.0000 mm") && err.contains("10.0000 mm"),
        "expected total and half distance in error, got: {err}"
    );
    assert!(
        err.contains("-45.0000 deg"),
        "expected taper angle in error, got: {err}"
    );
}
