// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_martensite::NamedPrismSnapshot;
use oblikovati_model::{
    feature::{
        FeatureId, part::PartFeatureDefinition, sketch_prism::SketchPrismDefinition,
        work_geometry::DatumLength,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator, SemanticReferenceName},
    sketch::{PlanarConstraint, Sketch2D},
};

fn document() -> DocumentGuid {
    "11111111-2222-3333-4444-555555555555".parse().unwrap()
}

fn owner(snapshot: DocumentSnapshot) -> DocumentEditHistory {
    let ids = RecipeIdAllocator::restore(None, snapshot.parameters.ids()).unwrap();
    DocumentEditHistory::new(snapshot, ids).unwrap()
}

fn named(history: &DocumentEditHistory) -> NamedPrismSnapshot {
    oblikovati_martensite::retain_named_sketch_prism(history, document(), FeatureId(1)).unwrap()
}

fn assert_centroid(actual: [f64; 3], expected: [f64; 3]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!(
            (actual - expected).abs() <= expected.abs().max(1.) * 1e-11,
            "centroid coordinate {actual}, expected {expected}"
        );
    }
}

fn assert_faces(body: &NamedPrismSnapshot, history: &DocumentEditHistory, depth: f64) {
    for role in ["start", "end"] {
        let face = body
            .face_report(history, document(), &key(role, &[1]))
            .unwrap();
        assert_analytic_scalar(face.area, 12.);
        assert_eq!(face.loops, 1);
        assert_centroid(
            face.centroid,
            [2., 1.5, if role == "start" { 0. } else { depth }],
        );
    }
    for (edge, length) in [(101, 4.), (102, 3.), (103, 4.), (104, 3.)] {
        let face = body
            .face_report(history, document(), &key("side", &[1, edge]))
            .unwrap();
        assert_analytic_scalar(face.area, length * depth);
        assert_eq!(
            face.role,
            oblikovati_martensite::PrismFaceRole::ProfileEdge(edge)
        );
        assert_eq!(face.loops, 1);
    }
}

fn holed_document(rotation: usize) -> DocumentSnapshot {
    let mut snapshot = selected_prism_document();
    add_fixed_sketch_hole(&mut snapshot);
    let mut selection = selected_sketch_boundary();
    selection.outer.rotate_left(rotation);
    selection.holes.push(selected_sketch_line_ring(111));
    let definition =
        SketchPrismDefinition::new(SKETCH, selection, [1., 2., -3.].map(DatumLength::Constant))
            .unwrap();
    let reads = definition.reads(&snapshot).unwrap();
    snapshot
        .work_geometry
        .replace(
            FeatureId(1),
            PartFeatureDefinition::SketchPrism(Box::new(definition)),
            reads,
        )
        .unwrap();
    solve_selected_sketches(&mut snapshot);
    snapshot
}

fn restored_owner(snapshot: &DocumentSnapshot) -> DocumentEditHistory {
    use oblikovati_persistence::package::DocumentPackage;
    let high_water = snapshot
        .work_geometry
        .features()
        .iter()
        .map(|feature| feature.id().0)
        .max()
        .unwrap_or(0);
    let sketch_high_water = snapshot
        .sketches
        .sketches()
        .iter()
        .map(|sketch| sketch.id().0)
        .max()
        .unwrap_or(0);
    let bytes = DocumentPackage::decode(b"schemaVersion: 3\ndocumentType: 1\n")
        .unwrap()
        .with_parameters(&snapshot.parameters, snapshot.parameters.units().clone())
        .unwrap()
        .with_sketches(&snapshot.sketches, sketch_high_water, 104)
        .unwrap()
        .with_work_geometry(&snapshot.work_geometry, high_water)
        .unwrap()
        .encode()
        .unwrap();
    let reopened = DocumentPackage::decode(&bytes).unwrap();
    let mut restored = DocumentSnapshot {
        parameters: reopened.restore_document_parameters().unwrap().parameters,
        sketches: reopened.restore_sketches().unwrap().sketches,
        work_geometry: reopened.restore_work_geometry().unwrap().program,
        assets: Default::default(),
        model_states: None,
        ipart_factory: None,
        assembly: None,
        drawing: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        sketch_settings: None,
        properties: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
    };
    solve_selected_sketches(&mut restored);
    owner(restored)
}

fn key(role: &str, sources: &[u64]) -> Vec<u8> {
    let kind = if role == "body" { 4 } else { 1 };
    SemanticReferenceName::new(document(), 1, kind, "sketch-prism", role, sources)
        .unwrap()
        .encode()
        .unwrap()
}

fn certified_resolution() -> oblikovati_martensite::PrismResolution {
    oblikovati_martensite::PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-5,
    }
}

fn certified(history: &DocumentEditHistory) -> NamedPrismSnapshot {
    oblikovati_martensite::retain_certified_named_sketch_prism(
        history,
        document(),
        FeatureId(1),
        certified_resolution(),
    )
    .unwrap()
}

fn cube_document() -> DocumentSnapshot {
    let mut snapshot = selected_prism_document();
    let mut recipe = snapshot.sketches.get(SKETCH).unwrap().geometry().recipe();
    for constraint in &mut recipe.constraints {
        if let PlanarConstraint::Distance { parameter, .. } = &mut constraint.relation {
            *parameter = 1;
        }
    }
    let geometry = Sketch2D::from_recipe(&recipe).unwrap();
    snapshot
        .sketches
        .replace_geometry(SKETCH, geometry)
        .unwrap();
    snapshot.parameters.set_expression(1, "10 mm").unwrap();
    solve_selected_sketches(&mut snapshot);
    let definition = SketchPrismDefinition::new(
        SKETCH,
        selected_sketch_boundary(),
        [
            DatumLength::Constant(0.),
            DatumLength::Constant(0.),
            DatumLength::Parameter(1),
        ],
    )
    .unwrap();
    let reads = definition.reads(&snapshot).unwrap();
    snapshot
        .work_geometry
        .replace(
            FeatureId(1),
            PartFeatureDefinition::SketchPrism(Box::new(definition)),
            reads,
        )
        .unwrap();
    snapshot
}

fn complete_named_candidate<O: oblikovati_session::TransactionObserver, F>(
    candidate: oblikovati_session::part_evaluation::CapturedPartCandidate<
        oblikovati_martensite::CapturedNamedSolid,
        F,
    >,
    transition: &oblikovati_model::history::EvaluationTransition,
    session: &oblikovati_session::DocumentSession<O>,
    document: DocumentGuid,
) -> Result<
    oblikovati_session::part_evaluation::CompletedPartEvaluation<
        oblikovati_martensite::NamedSolid,
        F,
    >,
    String,
> {
    let completed = oblikovati_martensite::complete_named_candidate(
        candidate.into_transfer(),
        session.document_id(),
        transition,
        session.history(),
        document,
    )?;
    session.complete_part_transfer(completed)
}

fn complete_named_checkpoints<O: oblikovati_session::TransactionObserver, F>(
    candidate: oblikovati_session::part_evaluation::CapturedPartCheckpointCandidate<
        oblikovati_martensite::CapturedNamedSolid,
        F,
    >,
    transition: &oblikovati_model::history::EvaluationTransition,
    session: &oblikovati_session::DocumentSession<O>,
    document: DocumentGuid,
) -> Result<
    oblikovati_session::part_evaluation::CompletedPartCheckpoints<
        oblikovati_martensite::NamedSolid,
        F,
    >,
    String,
> {
    let completed = oblikovati_martensite::complete_named_checkpoints(
        candidate.into_transfer(),
        session.document_id(),
        transition,
        session.history(),
        document,
    )?;
    session.complete_checkpoint_transfer(completed)
}

#[path = "named/named_checkpoint.rs"]
mod named_checkpoint;
#[path = "named/fillet_prefix_replay.rs"]
mod prefix_replay;
#[path = "named/private_full_replay.rs"]
mod private_full_replay;
#[path = "named/rebuild_projection.rs"]
mod projection;
