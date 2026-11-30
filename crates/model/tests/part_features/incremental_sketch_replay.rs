// SPDX-License-Identifier: GPL-2.0-only
//! Verify incremental sketch-edit replay counts exact kernel evaluations (#4210).
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        part::{PartBlendKind, PartFeatureEvaluator, PartFeatureFailure},
        sketch_prism::{
            PrismBoolean, ResolvedSketchPrism, SketchDirectedCurve, SketchPrismSelection,
        },
    },
    identity::SemanticReferenceName,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

#[derive(Clone, Debug, PartialEq)]
struct TrackedBody {
    producer: FeatureId,
    version: usize,
}

#[derive(Default)]
struct RecordingEvaluator {
    evaluated: Vec<FeatureId>,
    booleans: Vec<FeatureId>,
}

impl PartFeatureEvaluator for RecordingEvaluator {
    type Body = TrackedBody;
    type Failure = String;

    fn verify_body_reference(&self, _body: &TrackedBody, _key: &[u8]) -> Result<(), String> {
        Ok(())
    }

    fn resolve_planar_face(&self, _body: &TrackedBody, _key: &[u8]) -> Result<SketchPlane, String> {
        Ok(SketchPlane::xy())
    }

    fn evaluate_prism(
        &mut self,
        id: FeatureId,
        _input: ResolvedSketchPrism<'_>,
    ) -> Result<TrackedBody, String> {
        self.evaluated.push(id);
        Ok(TrackedBody {
            producer: id,
            version: self.evaluated.len(),
        })
    }

    fn evaluate_prism_boolean(
        &mut self,
        id: FeatureId,
        _target: &TrackedBody,
        _input: ResolvedSketchPrism<'_>,
        _operation: PrismBoolean,
    ) -> Result<TrackedBody, PartFeatureFailure<String>> {
        self.evaluated.push(id);
        self.booleans.push(id);
        Ok(TrackedBody {
            producer: id,
            version: self.evaluated.len(),
        })
    }

    fn evaluate_blend(
        &mut self,
        kind: PartBlendKind,
        _id: FeatureId,
        _body: &TrackedBody,
        _edges: &[Vec<u8>],
        _distance: f64,
    ) -> Result<TrackedBody, PartFeatureFailure<String>> {
        Err(kind.unsupported())
    }
}

fn add_rect_sketch(
    doc: &mut DocumentSnapshot,
    id: DocumentSketchId,
    name: &str,
    base: u64,
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let (p1, p2, p3, p4) = (
        SketchEntityId(base + 1),
        SketchEntityId(base + 2),
        SketchEntityId(base + 3),
        SketchEntityId(base + 4),
    );
    sketch.add_point(p1, [0., 0.]).unwrap();
    sketch.add_point(p2, [2., 0.]).unwrap();
    sketch.add_point(p3, [2., 2.]).unwrap();
    sketch.add_point(p4, [0., 2.]).unwrap();
    let (l1, l2, l3, l4) = (
        SketchEntityId(base + 11),
        SketchEntityId(base + 12),
        SketchEntityId(base + 13),
        SketchEntityId(base + 14),
    );
    sketch.add_line(l1, [p1, p2]).unwrap();
    sketch.add_line(l2, [p2, p3]).unwrap();
    sketch.add_line(l3, [p3, p4]).unwrap();
    sketch.add_line(l4, [p4, p1]).unwrap();
    doc.sketches
        .add(id, name, SketchPlane::xy(), sketch)
        .unwrap();
    solve_selected_sketches(doc);
    SketchPrismSelection {
        outer: vec![
            SketchDirectedCurve {
                curve: l1,
                reversed: false,
            },
            SketchDirectedCurve {
                curve: l2,
                reversed: false,
            },
            SketchDirectedCurve {
                curve: l3,
                reversed: false,
            },
            SketchDirectedCurve {
                curve: l4,
                reversed: false,
            },
        ],
        holes: Vec::new(),
    }
}

fn body_key(feature: FeatureId) -> Vec<u8> {
    SemanticReferenceName::new(
        "11111111-2222-3333-4444-555555555555".parse().unwrap(),
        feature.0,
        4,
        "sketch-prism",
        "body",
        &[1],
    )
    .unwrap()
    .encode()
    .unwrap()
}

fn three_feature_doc() -> DocumentSnapshot {
    let mut doc = part_document();
    // Feature 2: New Solid from SKETCH (1)
    let prism1 = prism_source();
    let reads1 = prism1.reads(&doc).unwrap();
    doc.work_geometry
        .append(AuthoredFeature::new(
            FeatureId(2),
            "Extrusion1",
            PartFeatureDefinition::SketchPrism(Box::new(prism1)),
            reads1,
        ))
        .unwrap();
    // Sketch 2 -> Feature 3: independent New Solid
    let sketch2 = DocumentSketchId(20);
    let sel2 = add_rect_sketch(&mut doc, sketch2, "Sketch2", 200);
    let prism2 = SketchPrismDefinition::new(
        sketch2,
        sel2,
        [
            DatumLength::Constant(0.),
            DatumLength::Constant(0.),
            DatumLength::Constant(1.5),
        ],
    )
    .unwrap();
    let reads2 = prism2.reads(&doc).unwrap();
    doc.work_geometry
        .append(AuthoredFeature::new(
            FeatureId(3),
            "Extrusion2",
            PartFeatureDefinition::SketchPrism(Box::new(prism2)),
            reads2,
        ))
        .unwrap();
    // Sketch 3 -> Feature 4: Join onto Feature 2 (depends on Feature 2, NOT Feature 3)
    let sketch3 = DocumentSketchId(30);
    let sel3 = add_rect_sketch(&mut doc, sketch3, "Sketch3", 300);
    let prism3 = SketchPrismDefinition::new(
        sketch3,
        sel3,
        [
            DatumLength::Constant(0.),
            DatumLength::Constant(0.),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Join, body_key(FeatureId(2)))
    .unwrap();
    let reads3 = prism3.reads(&doc).unwrap();
    doc.work_geometry
        .append(AuthoredFeature::new(
            FeatureId(4),
            "Extrusion3",
            PartFeatureDefinition::SketchPrism(Box::new(prism3)),
            reads3,
        ))
        .unwrap();
    doc
}

#[test]
fn editing_unused_sketch_performs_zero_feature_evaluations() {
    let doc = three_feature_doc();
    let mut initial = RecordingEvaluator::default();
    let checkpoints = doc.evaluate_part_with_checkpoints(&mut initial).unwrap();
    assert_eq!(
        initial.evaluated,
        vec![FeatureId(2), FeatureId(3), FeatureId(4)]
    );
    assert_eq!(initial.booleans, vec![FeatureId(4)]);

    // Create an unrelated sketch and edit it — zero features should evaluate.
    let mut edited = doc.clone();
    let unused = DocumentSketchId(40);
    edited
        .sketches
        .add(unused, "Sketch4", SketchPlane::xy(), Sketch2D::default())
        .unwrap();
    let mut after_create = RecordingEvaluator::default();
    let replayed = checkpoints
        .replay_incremental(&edited, &mut after_create, None, || false)
        .unwrap();
    assert_eq!(replayed.evaluated_features, 0);
    assert!(after_create.evaluated.is_empty());
    assert!(after_create.booleans.is_empty());

    // Edit the unrelated sketch — still zero feature evaluations.
    let mut edited2 = edited.clone();
    edited2.sketches.set_visible(unused, false).unwrap();
    let mut after_edit = RecordingEvaluator::default();
    let replayed2 = replayed
        .checkpoints
        .replay_incremental(&edited2, &mut after_edit, None, || false)
        .unwrap();
    assert_eq!(replayed2.evaluated_features, 0);
    assert!(after_edit.evaluated.is_empty());
    assert!(after_edit.booleans.is_empty());
}

#[test]
fn editing_used_sketch_reevaluates_only_its_feature_and_dependents() {
    let doc = three_feature_doc();
    let mut initial = RecordingEvaluator::default();
    let checkpoints = doc.evaluate_part_with_checkpoints(&mut initial).unwrap();

    // Edit SKETCH (used by Feature 2; Feature 4 joins onto Feature 2; Feature 3 is independent).
    let mut edit_s1 = doc.clone();
    edit_s1.sketches.set_visible(SKETCH, false).unwrap();
    let mut eval_s1 = RecordingEvaluator::default();
    let replayed_s1 = checkpoints
        .replay_incremental(&edit_s1, &mut eval_s1, None, || false)
        .unwrap();
    assert_eq!(eval_s1.evaluated, vec![FeatureId(2), FeatureId(4)]);
    assert_eq!(eval_s1.booleans, vec![FeatureId(4)]);
    // Independent Feature 3 must keep its original cached body!
    assert_eq!(
        replayed_s1.checkpoints.result().body(FeatureId(3)),
        checkpoints.result().body(FeatureId(3))
    );

    // Edit Sketch2 (used ONLY by Feature 3; neither Feature 2 nor Feature 4 depends on it).
    let mut edit_s2 = edit_s1.clone();
    edit_s2
        .sketches
        .set_visible(DocumentSketchId(20), false)
        .unwrap();
    let mut eval_s2 = RecordingEvaluator::default();
    let replayed_s2 = replayed_s1
        .checkpoints
        .replay_incremental(&edit_s2, &mut eval_s2, None, || false)
        .unwrap();
    assert_eq!(eval_s2.evaluated, vec![FeatureId(3)]);
    assert!(eval_s2.booleans.is_empty());
    assert_eq!(
        replayed_s2.checkpoints.result().body(FeatureId(4)),
        replayed_s1.checkpoints.result().body(FeatureId(4))
    );
}
