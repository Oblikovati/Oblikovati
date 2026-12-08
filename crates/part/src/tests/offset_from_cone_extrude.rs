// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite regression tests for offset-from-surface on conical faces (#4238).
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
            ExtrudeEndCondition, PrismBoolean, SketchDirectedCurve, SketchPrismDefinition,
            SketchPrismDirection, SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
        work_plane::{WorkPlaneFaceReference, WorkPlaneReference},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

const DOC: &str = "11111111-2222-3333-4444-555555555557";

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

fn add_hex_sketch(
    snapshot: &mut DocumentSnapshot,
    id: u64,
    name: &str,
    plane: SketchPlane,
    radius_cm: f64,
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let base = id * 100;
    for i in 0..6_u64 {
        let angle = (i as f64) * std::f64::consts::FRAC_PI_3;
        sketch
            .add_point(
                SketchEntityId(base + i + 1),
                [radius_cm * angle.cos(), radius_cm * angle.sin()],
            )
            .unwrap();
    }
    let mut outer = Vec::with_capacity(6);
    for i in 0..6_u64 {
        let a = SketchEntityId(base + i + 1);
        let b = SketchEntityId(base + ((i + 1) % 6) + 1);
        let curve = SketchEntityId(base + 10 + i);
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

fn setup_tappino_dimple(
    document: DocumentGuid,
    hex_plane: SketchPlane,
    hex_radius_cm: f64,
) -> (
    DocumentEditHistory,
    SketchPrismSelection,
    Vec<u8>,
    Vec<u8>,
    f64,
) {
    let mut snapshot = document_snapshot::empty_snapshot();
    let base_sel = add_circle_sketch(&mut snapshot, 1, "Sketch1", SketchPlane::xy(), 0.3);
    let cut_sel = add_circle_sketch(&mut snapshot, 2, "Sketch2", plane_at_z(0.8), 0.2);
    let hex_sel = add_hex_sketch(&mut snapshot, 3, "Sketch3", hex_plane, hex_radius_cm);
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
    let tok1 = history.begin("Estrusione1").unwrap();
    let base_id = history
        .edit(&tok1, |s, ids| {
            s.create_sketch_prism("Estrusione1", base_def, ids)
        })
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
    let tok2 = history.begin("Taglio-Estrusione1").unwrap();
    let cut_id = history
        .edit(&tok2, |s, ids| {
            s.create_sketch_prism("Taglio-Estrusione1", cut_def, ids)
        })
        .unwrap();
    history.commit(&tok2, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .expect("dimple evaluation");
    let body = eval.body(cut_id).expect("cut body");
    let body_key = body
        .body_reference_key(&history, document)
        .unwrap()
        .to_vec();
    let before_vol = body
        .physical_properties(&history, document, &body_key)
        .unwrap()
        .geometry
        .volume;
    let face_keys = body.reference_keys(&history, document).unwrap();
    let cone_face = face_keys
        .into_iter()
        .find(|fk| {
            body.face_topology(&history, document, fk)
                .map(|t| t.surface == PrismSurfaceKind::Cone)
                .unwrap_or(false)
        })
        .expect("conical dimple face");
    (history, hex_sel, body_key, cone_face, before_vol)
}

#[test]
fn tappino_offset_from_cone_removes_exact_27mm3() {
    let document: DocumentGuid = DOC.parse().unwrap();
    let (mut history, hex_sel, body_key, cone_face, before_vol) =
        setup_tappino_dimple(document, plane_at_z(0.8), 3.0_f64.sqrt() * 0.1);
    let target = WorkPlaneReference::Face(WorkPlaneFaceReference::new(cone_face).unwrap());
    let hex_def = SketchPrismDefinition::directional(
        DocumentSketchId(3),
        hex_sel,
        SketchPrismDirection::Negative,
        ExtrudeEndCondition::OffsetFromSurface {
            target,
            offset: DatumLength::Constant(0.3),
            reverse_offset: false,
        },
        None,
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Cut, body_key)
    .unwrap();
    let tok3 = history.begin("Taglio-Estrusione2").unwrap();
    let hex_id = history
        .edit(&tok3, |s, ids| {
            s.create_sketch_prism("Taglio-Estrusione2", hex_def, ids)
        })
        .unwrap();
    history.commit(&tok3, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .expect("hex cut evaluation");
    let body = eval.body(hex_id).expect("certified body after hex cut");
    let key = body.body_reference_key(&history, document).unwrap();
    let after_vol = body
        .physical_properties(&history, document, key)
        .unwrap()
        .geometry
        .volume;
    let removed = before_vol - after_vol;
    assert!(
        (removed - 0.0270).abs() < 1e-4,
        "expected 0.027000 cm^3 removed, got {removed:.6} cm^3"
    );
}

#[test]
fn cone_offset_from_surface_reverse_offset_flips_direction() {
    let document: DocumentGuid = DOC.parse().unwrap();
    let hex_r_cm = 0.12_f64;
    let offset_cm = 0.15_f64;
    let hex_area_cm2 = 1.5 * 3.0_f64.sqrt() * hex_r_cm * hex_r_cm;

    let mut boss_vols = Vec::new();
    for reverse_offset in [false, true] {
        let (mut history, hex_sel, _, cone_face, _) =
            setup_tappino_dimple(document, SketchPlane::xy(), hex_r_cm);
        let target = WorkPlaneReference::Face(WorkPlaneFaceReference::new(cone_face).unwrap());
        let boss_def = SketchPrismDefinition::directional(
            DocumentSketchId(3),
            hex_sel,
            SketchPrismDirection::Positive,
            ExtrudeEndCondition::OffsetFromSurface {
                target,
                offset: DatumLength::Constant(offset_cm),
                reverse_offset,
            },
            None,
        )
        .unwrap();
        let tok3 = history.begin("OffsetBoss").unwrap();
        let boss_id = history
            .edit(&tok3, |s, ids| {
                s.create_sketch_prism("OffsetBoss", boss_def, ids)
            })
            .unwrap();
        history.commit(&tok3, false).unwrap();

        let mut evaluator =
            CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let eval = history
            .snapshot()
            .evaluate_part_features(&mut evaluator)
            .expect("boss evaluation");
        let body = eval.body(boss_id).expect("certified boss body");
        let key = body.body_reference_key(&history, document).unwrap();
        boss_vols.push(
            body.physical_properties(&history, document, key)
                .unwrap()
                .geometry
                .volume,
        );
    }

    let expected_diff = hex_area_cm2 * (2.0 * offset_cm / 60.0_f64.to_radians().sin());
    let actual_diff = boss_vols[1] - boss_vols[0];
    assert!(
        (actual_diff - expected_diff).abs() < 1e-4,
        "expected reverseOffset volume diff {expected_diff:.6} cm^3, got {actual_diff:.6} cm^3"
    );
}
