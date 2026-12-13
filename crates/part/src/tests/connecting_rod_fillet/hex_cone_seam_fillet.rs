// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for axial fillets meeting a conical chamfer seam (#4349).

use std::f64::consts::FRAC_PI_3;

use super::{DOC_STR, fixture::empty_snapshot, rod_setup::resolution};
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::{CertifiedNamedSolidEvaluator, NamedSolid};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus, FeatureId,
        fillet::FilletDefinition,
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

struct HexFilletMetrics {
    volume_cm3: f64,
    face_count: usize,
    max_tol_mm: f64,
}

fn solve_and_select(
    snap: &mut DocumentSnapshot,
    id: DocumentSketchId,
    name: &str,
    plane: SketchPlane,
    sk: Sketch2D,
    outer: Vec<SketchDirectedCurve>,
) -> SketchPrismSelection {
    snap.sketches.add(id, name, plane, sk).unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;
    SketchPrismSelection {
        outer,
        holes: Vec::new(),
    }
}

fn add_hex_sketch(snap: &mut DocumentSnapshot, angle_deg: f64) -> SketchPrismSelection {
    let radius = 0.5 / (30.0_f64.to_radians()).cos();
    let base = angle_deg.to_radians();
    let mut sk = Sketch2D::default();
    let mut outer = Vec::with_capacity(6);
    for i in 0..6 {
        let theta = base + (i as f64) * FRAC_PI_3;
        let pt = [radius * theta.cos(), radius * theta.sin()];
        sk.add_point(SketchEntityId(i + 1), pt).unwrap();
    }
    for i in 0..6 {
        let lid = SketchEntityId(10 + i);
        let endpoints = [SketchEntityId(i + 1), SketchEntityId((i + 1) % 6 + 1)];
        sk.add_line(lid, endpoints).unwrap();
        outer.push(SketchDirectedCurve {
            curve: lid,
            reversed: false,
        });
    }
    solve_and_select(
        snap,
        DocumentSketchId(1),
        "Hex",
        SketchPlane::xy(),
        sk,
        outer,
    )
}

fn add_chamfer_circle(snap: &mut DocumentSnapshot) -> SketchPrismSelection {
    let mut sk = Sketch2D::default();
    let (center, circle) = (SketchEntityId(101), SketchEntityId(102));
    sk.add_point(center, [0.0, 0.0]).unwrap();
    sk.add_circle(circle, center, 0.48).unwrap();
    let plane = SketchPlane::new(
        [0.0, 0.0, 0.4],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let outer = vec![SketchDirectedCurve {
        curve: circle,
        reversed: false,
    }];
    solve_and_select(snap, DocumentSketchId(2), "ChamferCircle", plane, sk, outer)
}

fn commit_prism(
    history: &mut DocumentEditHistory,
    name: &str,
    def: SketchPrismDefinition,
) -> FeatureId {
    let tok = history.begin(name).unwrap();
    let id = history
        .edit(&tok, |s, ids| s.create_sketch_prism(name, def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    id
}

fn build_chamfered_hex(angle_deg: f64) -> (DocumentEditHistory, DocumentGuid, FeatureId) {
    let document: DocumentGuid = DOC_STR.parse().unwrap();
    let mut snap = empty_snapshot();
    let hex_sel = add_hex_sketch(&mut snap, angle_deg);
    let circle_sel = add_chamfer_circle(&mut snap);
    let mut history = DocumentEditHistory::new(snap, RecipeIdAllocator::default()).unwrap();
    let disp = [
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.4),
    ];
    let hex_def = SketchPrismDefinition::new(DocumentSketchId(1), hex_sel, disp).unwrap();
    let hex_id = commit_prism(&mut history, "HexHead", hex_def);
    let cone_def = chamfer_cone_cut_definition(circle_sel, body_key(&history, document, hex_id));
    let cone_id = commit_prism(&mut history, "TopChamfer", cone_def);
    (history, document, cone_id)
}

fn chamfer_cone_cut_definition(
    circle_sel: SketchPrismSelection,
    target_key: Vec<u8>,
) -> SketchPrismDefinition {
    let disp = [
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.0),
        DatumLength::Constant(5.2),
    ];
    SketchPrismDefinition::new(DocumentSketchId(2), circle_sel, disp)
        .unwrap()
        .with_direction(SketchPrismDirection::Negative)
        .unwrap()
        .with_taper(Some(DatumAngle::constant(FRAC_PI_3).unwrap()))
        .unwrap()
        .with_boolean_target(PrismBoolean::Cut, target_key)
        .unwrap()
        .with_flip_side_to_cut(true)
        .unwrap()
}

fn body_key(history: &DocumentEditHistory, document: DocumentGuid, fid: FeatureId) -> Vec<u8> {
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    res.body(fid)
        .unwrap()
        .body_reference_key(history, document)
        .unwrap()
        .to_vec()
}

fn is_axial_edge(segments: &[[[f64; 3]; 2]]) -> bool {
    let (Some(first), Some(last)) = (segments.first(), segments.last()) else {
        return false;
    };
    let (a, b) = (first[0], last[1]);
    (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4 && (a[2] - b[2]).abs() > 0.05
}

fn axial_edge_keys(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Vec<Vec<u8>> {
    body.edge_reference_keys(history, document)
        .unwrap()
        .into_iter()
        .filter(|key| {
            body.edge_display_segments(history, document, key, 0.01)
                .map(|segs| is_axial_edge(&segs))
                .unwrap_or(false)
        })
        .collect()
}

fn eval_filleted_hex(angle_deg: f64, radius_cm: f64) -> HexFilletMetrics {
    let (mut history, document, cone_id) = build_chamfered_hex(angle_deg);
    let (target_key, edges) = target_and_axial_edges(&history, document, cone_id);
    assert_eq!(edges.len(), 6, "expected six axial hex edges");
    let fdef = FilletDefinition::new(target_key, edges, DatumLength::Constant(radius_cm)).unwrap();
    let tok = history.begin("HexAxialFillet").unwrap();
    let fid = history
        .edit(&tok, |s, ids| s.create_fillet("HexAxialFillet", fdef, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    measure_fillet(&history, document, fid)
}

fn target_and_axial_edges(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    cone_id: FeatureId,
) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let body = res.body(cone_id).unwrap();
    let key = body.body_reference_key(history, document).unwrap().to_vec();
    (key, axial_edge_keys(body, history, document))
}

fn measure_fillet(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    fid: FeatureId,
) -> HexFilletMetrics {
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let status = &res
        .health()
        .iter()
        .find(|h| h.feature == fid)
        .unwrap()
        .status;
    assert_eq!(
        *status,
        FeatureEvaluationStatus::Healthy,
        "chamfered hex axial fillet must stay Healthy (#4349), got: {status:?}"
    );
    let body = res.body(fid).expect("healthy fillet must produce a solid");
    let tol = body.achieved_tolerance().unwrap();
    HexFilletMetrics {
        volume_cm3: body.volume(history, document).unwrap(),
        face_count: body.face_reference_keys(history, document).unwrap().len(),
        max_tol_mm: tol.vertex.max(tol.edge).max(tol.face) * 10.0,
    }
}

#[test]
fn chamfered_hex_axial_fillet_survives_cone_seam_crossing() {
    for radius_cm in [0.03, 0.05] {
        let on_seam = eval_filleted_hex(0.0, radius_cm);
        let off_seam = eval_filleted_hex(30.0, radius_cm);
        assert_eq!(on_seam.face_count, 15, "radius={radius_cm} cm face count");
        assert_eq!(off_seam.face_count, 15, "radius={radius_cm} cm face count");
        assert!(
            (on_seam.volume_cm3 - off_seam.volume_cm3).abs() < 1e-5,
            "seam-on-corner volume {} must match rotated baseline {}",
            on_seam.volume_cm3,
            off_seam.volume_cm3,
        );
        assert!(
            on_seam.max_tol_mm < 0.0015,
            "seam-on-corner max tolerance {:.4} mm must stay below 0.0015 mm",
            on_seam.max_tol_mm,
        );
    }
}
