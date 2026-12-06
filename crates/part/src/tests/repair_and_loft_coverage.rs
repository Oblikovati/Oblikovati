// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral coverage for Repair Bodies B-rep evaluation/diagnostics, Sketch Loft
//! (solid, surface, center line, placed section, conditioned takeoff), and Part replay checkpoints.

use crate::eval_source::PartEvalSnapshot;
use crate::feature::{
    AuthoredFeature, FeatureEvaluationStatus, FeatureId, FeatureReadKey,
    part::{PartFeatureDefinition, PartFeatureProgramError},
    repair_bodies::{
        RepairBodiesDefinition, RepairBodiesRecipe, RepairBodyOperation, RepairBodyStatus,
    },
    sketch_loft::{
        LoftTakeoffCondition, ResolvedLoftCenterLine, ResolvedLoftCircle, ResolvedSketchLoft,
        SketchLoftCenterLine, SketchLoftDefinition, SketchLoftOutput, SketchLoftPlacedSection,
        SketchLoftRecipe, SketchLoftSection,
    },
    sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
    work_geometry::DatumLength,
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use crate::identity::{DocumentGuid, RecipeIdAllocator, SemanticReferenceName};
use crate::kernel::{
    CertifiedNamedSolidEvaluator, EvaluationFailureKind, NamedSolid, PartKernelEvaluator,
    PrismMeshOptions, PrismResolution, PrismResolutionPolicy, check_loft_guide_closure,
    loft::build_loft,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use crate::tests::harness::{TestHistory, document_snapshot::empty_snapshot};
use oblikovati_foundation::HasEvaluationScope;
use oblikovati_sketch::DocumentSketchId;
use std::f64::consts::PI;

fn policy() -> PrismResolutionPolicy {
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

fn eval_body(history: &TestHistory, doc: DocumentGuid, feature: FeatureId) -> NamedSolid {
    let mut ev = CertifiedNamedSolidEvaluator::with_optional_policy(history, doc, Some(policy()));
    let res = ev.evaluate_private_candidate(history.snapshot()).unwrap();
    let health = res.health().to_vec();
    res.into_body(feature)
        .unwrap_or_else(|| panic!("expected body for {feature:?}, health={health:?}"))
}

fn rect_sketch_at(
    base: u64,
    [x0, y0]: [f64; 2],
    [w, h]: [f64; 2],
) -> (Sketch2D, SketchPrismSelection) {
    let pts = [[x0, y0], [x0 + w, y0], [x0 + w, y0 + h], [x0, y0 + h]];
    let mut sk = Sketch2D::default();
    for (i, pos) in pts.into_iter().enumerate() {
        let pid = SketchEntityId(base + i as u64 + 1);
        sk.add_point(pid, pos).unwrap();
        sk.add_fix_constraint(base + i as u64 + 1, pid, pos)
            .unwrap();
    }
    let outer = (0..4u64)
        .map(|i| {
            let lid = SketchEntityId(base + 101 + i);
            sk.add_line(
                lid,
                [
                    SketchEntityId(base + i + 1),
                    SketchEntityId(base + (i + 1) % 4 + 1),
                ],
            )
            .unwrap();
            SketchDirectedCurve {
                curve: lid,
                reversed: false,
            }
        })
        .collect();
    (
        sk,
        SketchPrismSelection {
            outer,
            holes: vec![],
        },
    )
}

fn rect_sketch(origin: [f64; 2], size: [f64; 2]) -> (Sketch2D, SketchPrismSelection) {
    rect_sketch_at(0, origin, size)
}

fn top_face_idx(body: &NamedSolid, history: &TestHistory, doc: DocumentGuid) -> usize {
    body.face_reference_keys(history, doc)
        .unwrap()
        .iter()
        .enumerate()
        .find_map(|(i, k)| {
            ((body.face_plane(history, doc, k).ok()?.recipe().origin[2] - 2.0).abs() < 1e-4)
                .then_some(i)
        })
        .expect("planar top face at z = 2")
}

fn top_edges(body: &NamedSolid, history: &TestHistory, doc: DocumentGuid) -> Vec<Vec<u8>> {
    body.edge_reference_keys(history, doc)
        .unwrap()
        .into_iter()
        .filter(|k| {
            body.resolve_straight_edge(history, doc, k).is_ok_and(|ax| {
                (ax.origin()[2] - 2.0).abs() < 1e-3 && ax.direction()[2].abs() < 1e-3
            })
        })
        .collect()
}

fn apply_repair(
    history: &mut TestHistory,
    doc: DocumentGuid,
    id: FeatureId,
    def: RepairBodiesDefinition,
) -> NamedSolid {
    let tok = history.begin("Repair Op").unwrap();
    history
        .edit(&tok, |s, _| s.replace_repair_bodies(id, def))
        .unwrap();
    history.commit(&tok, false).unwrap();
    eval_body(history, doc, id)
}

fn prism_def(sk: u64, sel: SketchPrismSelection, z: DatumLength) -> SketchPrismDefinition {
    SketchPrismDefinition::new(
        DocumentSketchId(sk),
        sel,
        [DatumLength::Constant(0.0), DatumLength::Constant(0.0), z],
    )
    .unwrap()
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

mod cases_1;
mod cases_2;
mod cases_3;
