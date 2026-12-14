// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite Coil kernel verification across helical, spiral, tapered, reversed, closed-end, and package reopen.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        sketch_coil::{
            CoilAxisSource, CoilEndTreatment, CoilHandedness, CoilMethod, SketchCoilDefinition,
            SketchCoilRecipe,
        },
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        work_axis::WorkAxisReference,
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use crate::tests::harness::oblikovati_persistence::package::DocumentPackage;

const DOC: &str = "11111111-2222-3333-4444-555555555555";
const SKETCH_ID: DocumentSketchId = DocumentSketchId(1);
const CIRCLE_ID: SketchEntityId = SketchEntityId(3);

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

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn snapshot_with_offset_circle() -> (DocumentSnapshot, SketchPrismSelection) {
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(2), [-2.0, -1.25]).unwrap();
    sketch
        .add_circle(CIRCLE_ID, SketchEntityId(2), 0.25)
        .unwrap();
    snapshot
        .sketches
        .add(SKETCH_ID, "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    solve(&mut snapshot);
    let selection = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: CIRCLE_ID,
            reversed: false,
        }],
        holes: Vec::new(),
    };
    (snapshot, selection)
}

#[test]
fn coil_builds_certified_helix_spiral_taper_reversed_closed_ends_and_reopens() {
    let (snapshot, selection) = snapshot_with_offset_circle();
    let document: DocumentGuid = DOC.parse().unwrap();
    let cases = [
        (
            "helix-left",
            CoilMethod::PitchAndRevolution,
            CoilHandedness::Left,
            0.0,
            false,
            None,
        ),
        (
            "helix-right",
            CoilMethod::PitchAndRevolution,
            CoilHandedness::Right,
            0.0,
            false,
            None,
        ),
        (
            "spiral",
            CoilMethod::Spiral,
            CoilHandedness::Left,
            0.0,
            false,
            None,
        ),
        (
            "taper-5deg",
            CoilMethod::PitchAndRevolution,
            CoilHandedness::Left,
            5.0_f64.to_radians(),
            false,
            None,
        ),
        (
            "taper-reversed",
            CoilMethod::PitchAndRevolution,
            CoilHandedness::Left,
            5.0_f64.to_radians(),
            true,
            None,
        ),
        (
            "closed-ends",
            CoilMethod::PitchAndRevolution,
            CoilHandedness::Right,
            0.0,
            false,
            Some(CoilEndTreatment {
                flat_angle: DatumAngle::constant(90.0_f64.to_radians()).unwrap(),
                transition_angle: DatumAngle::constant(90.0_f64.to_radians()).unwrap(),
            }),
        ),
    ];
    for (name, method, handedness, taper_rad, axis_reversed, end) in cases {
        let def = SketchCoilDefinition::from_recipe(&SketchCoilRecipe {
            version: 1,
            sketch: SKETCH_ID,
            selection: selection.clone(),
            axis: CoilAxisSource::WorkAxis(WorkAxisReference::OriginY),
            axis_reversed,
            method,
            pitch: Some(DatumLength::Constant(1.5)),
            revolutions: Some(2.5),
            height: None,
            taper: DatumAngle::constant(taper_rad).unwrap(),
            handedness,
            start_end: end,
            end_end: end,
            boolean_target: None,
        })
        .unwrap();
        let mut history =
            DocumentEditHistory::new(snapshot.clone(), RecipeIdAllocator::default()).unwrap();
        let token = history.begin(name).unwrap();
        let feature = history
            .edit(&token, |snap, ids| {
                snap.create_sketch_coil("Coil1", def, ids)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        let mut backend =
            CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let part = backend
            .evaluate_private_candidate(history.snapshot())
            .unwrap();
        assert_eq!(
            part.ordered_bodies().count(),
            1,
            "{name}: {:?}",
            part.health()
        );
        let body = part.body(feature).unwrap();
        assert_eq!(
            body.reference_keys(&history, document).unwrap().len(),
            4,
            "{name}"
        );
        assert!(body.volume(&history, document).unwrap() > 5.0, "{name}");
    }

    // Verify Part program v45 package round-trip reopen.
    let def = SketchCoilDefinition::from_recipe(&SketchCoilRecipe {
        version: 1,
        sketch: SKETCH_ID,
        selection,
        axis: CoilAxisSource::WorkAxis(WorkAxisReference::OriginY),
        axis_reversed: false,
        method: CoilMethod::PitchAndRevolution,
        pitch: Some(DatumLength::Constant(1.5)),
        revolutions: Some(2.5),
        height: None,
        taper: DatumAngle::constant(0.0).unwrap(),
        handedness: CoilHandedness::Left,
        start_end: None,
        end_end: None,
        boolean_target: None,
    })
    .unwrap();
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let token = history.begin("Coil1").unwrap();
    let _feature = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_coil("Coil1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let program = history.snapshot().work_geometry.part_recipe().unwrap();
    assert_eq!(program.version, 45);

    let current = history.snapshot();
    let package = DocumentPackage::decode(b"schemaVersion: 3\ndocumentType: 1\n")
        .unwrap()
        .with_sketch_reservations(&current.sketches, history.sketch_reservations())
        .unwrap()
        .with_work_geometry(&current.work_geometry, history.feature_high_water())
        .unwrap();
    let reopened = DocumentPackage::decode(&package.encode().unwrap()).unwrap();
    let mut restored = document_snapshot::empty_snapshot();
    restored.work_geometry = reopened.restore_work_geometry().unwrap().program;
    restored.sketches = reopened.restore_sketches().unwrap().sketches;
    solve(&mut restored);
    let reopened_history =
        DocumentEditHistory::new(restored, RecipeIdAllocator::default()).unwrap();
    let mut backend =
        CertifiedNamedSolidEvaluator::with_policy(&reopened_history, document, resolution());
    let part = backend
        .evaluate_private_candidate(reopened_history.snapshot())
        .unwrap();
    assert_eq!(part.ordered_bodies().count(), 1, "{:?}", part.health());
}

fn model_relative_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-7,
            sew: 1e-7,
            angular: 1e-9,
            display_chordal: 0.01,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-4,
    }
}

fn build_xz_coil(
    r_cm: f64,
    major_r_cm: f64,
    pitch_cm: f64,
    revs: f64,
    axis_reversed: bool,
    handedness: CoilHandedness,
) -> Result<(f64, [f64; 3]), String> {
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    sketch
        .add_point(SketchEntityId(2), [major_r_cm, 0.0])
        .unwrap();
    sketch
        .add_circle(CIRCLE_ID, SketchEntityId(2), r_cm)
        .unwrap();
    snapshot
        .sketches
        .add(SKETCH_ID, "Sketch1", SketchPlane::xz(), sketch)
        .unwrap();
    solve(&mut snapshot);
    let selection = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: CIRCLE_ID,
            reversed: false,
        }],
        holes: Vec::new(),
    };
    let def = SketchCoilDefinition::from_recipe(&SketchCoilRecipe {
        version: 1,
        sketch: SKETCH_ID,
        selection,
        axis: CoilAxisSource::WorkAxis(WorkAxisReference::OriginZ),
        axis_reversed,
        method: CoilMethod::PitchAndRevolution,
        pitch: Some(DatumLength::Constant(pitch_cm)),
        revolutions: Some(revs),
        height: None,
        taper: DatumAngle::constant(0.0).unwrap(),
        handedness,
        start_end: None,
        end_end: None,
        boolean_target: None,
    })
    .unwrap();
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let token = history.begin("Coil1").unwrap();
    let feature = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_coil("Coil1", def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let document: DocumentGuid = DOC.parse().unwrap();
    let mut backend =
        CertifiedNamedSolidEvaluator::with_policy(&history, document, model_relative_policy());
    let part = backend
        .evaluate_private_candidate(history.snapshot())
        .map_err(|err| format!("{err:?}"))?;
    let body = part
        .body(feature)
        .ok_or_else(|| format!("coil body missing: {:?}", part.health()))?;
    let key = body
        .body_reference_key(&history, document)
        .map_err(|err| format!("{err:?}"))?;
    let props = body
        .physical_properties(&history, document, key)
        .map_err(|err| format!("{err:?}"))?;
    Ok((props.geometry.volume, props.geometry.centroid))
}

#[test]
fn coil_issue_4359_thin_profiles_centroid_and_steep_groove() {
    let cases = [
        ("case1_r0.3_R2.4_p1_rev6", 0.03, 0.24, 0.1, 6.0),
        ("case2_r0.5_R10_p8_rev1", 0.05, 1.0, 0.8, 1.0),
        ("case3_r0.8_R5.7_p4_rev9.5", 0.08, 0.57, 0.4, 9.5),
        ("case4_r1.0_R5_p2.4_rev5", 0.10, 0.5, 0.24, 5.0),
        ("case5a_r2.0_R10_p8_rev1", 0.20, 1.0, 0.8, 1.0),
        ("case5b_r2.0_R10_p8_rev0.25", 0.20, 1.0, 0.8, 0.25),
        ("case6_r2.0_R10_p409_rev0.11", 0.20, 1.0, 40.9, 0.11),
    ];
    for (name, r, major_r, pitch, revs) in cases {
        let (vol, com) = build_xz_coil(r, major_r, pitch, revs, false, CoilHandedness::Right)
            .unwrap_or_else(|err| panic!("{name}: coil failed: {err}"));
        let expected_z = 0.5 * pitch * revs;
        let expected_vol = std::f64::consts::TAU * major_r * std::f64::consts::PI * r * r * revs;
        assert!(
            (com[2] - expected_z).abs() < 1e-3,
            "{name}: centroid Z expected {expected_z:.6} cm, got {:.6} cm",
            com[2]
        );
        let rel_vol = (vol - expected_vol).abs() / expected_vol;
        assert!(
            rel_vol < 1e-3,
            "{name}: volume expected {expected_vol:.6} cm^3, got {vol:.6} cm^3 (rel {rel_vol:.6})"
        );
    }
}

#[test]
fn coil_issue_4360_negative_direction_independent_of_handedness() {
    for handedness in [CoilHandedness::Right, CoilHandedness::Left] {
        let (pos_vol, pos_com) =
            build_xz_coil(0.20, 1.0, 0.8, 1.0, false, handedness).expect("positive coil");
        let (neg_vol, neg_com) =
            build_xz_coil(0.20, 1.0, 0.8, 1.0, true, handedness).expect("negative coil");
        assert!(
            (pos_com[2] - 0.4).abs() < 1e-3,
            "{handedness:?}: positive centroid Z expected 0.4 cm, got {:.6}",
            pos_com[2]
        );
        assert!(
            (neg_com[2] - (-0.4)).abs() < 1e-3,
            "{handedness:?}: negative centroid Z expected -0.4 cm, got {:.6}",
            neg_com[2]
        );
        assert!(
            ((pos_vol - neg_vol).abs() / pos_vol) < 1e-3,
            "{handedness:?}: volume mismatch pos={pos_vol} neg={neg_vol}"
        );
    }
}
