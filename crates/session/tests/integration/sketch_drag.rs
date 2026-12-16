// SPDX-License-Identifier: GPL-2.0-only
//! Session-level certified 2D sketch drag: preview/commit parity, undo/redo, and explicit declines.
use oblikovati_api::wire::TransactionEventPayload;
use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::RecipeIdAllocator,
    parameter::ParameterCollection,
    property::DocumentProperties,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchDragDecline, SketchEntityId,
        SketchPlane, SketchPoint2D, SketchRelationId,
    },
    units::UnitsOfMeasure,
};
use oblikovati_session::{
    DocumentSession, SessionSketchDragCommit, SessionSketchDragPreview, TransactionObserver,
};

struct NoopObserver;
impl TransactionObserver for NoopObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}

fn session_with_sketch(geometry: Sketch2D) -> (DocumentSession<NoopObserver>, DocumentSketchId) {
    let mut sketches = DocumentSketches::default();
    let id = DocumentSketchId(1);
    sketches
        .add(id, "Sketch1", SketchPlane::xy(), geometry)
        .unwrap();
    let snapshot = DocumentSnapshot {
        work_geometry: Default::default(),
        sketches,
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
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
        parameters: ParameterCollection::new(UnitsOfMeasure::default()),
        properties: DocumentProperties::default(),
    };
    let history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    (DocumentSession::new(1, history, NoopObserver), id)
}

fn horizontal_line_sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [4., 0.]).unwrap();
    sketch
        .add_line(SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Horizontal {
                points: [SketchEntityId(1), SketchEntityId(2)],
            },
        )
        .unwrap();
    sketch
}

#[test]
fn fixed_horizontal_line_drag_has_preview_commit_parity_and_undo_redo() {
    let (mut session, sketch) = session_with_sketch(horizontal_line_sketch());
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [6., 3.],
    };
    let initial_gen = session.generation();
    let SessionSketchDragPreview::Certified(preview) = session
        .preview_certified_sketch_drag(sketch, &[target])
        .unwrap()
    else {
        panic!("expected certified preview");
    };
    assert_eq!(session.generation(), initial_gen);
    assert_eq!(
        preview.geometry.point(SketchEntityId(1)).unwrap().position,
        [0., 0.]
    );
    assert_eq!(
        preview.geometry.point(SketchEntityId(2)).unwrap().position,
        [6., 0.]
    );

    let SessionSketchDragCommit::Certified {
        dragged, changed, ..
    } = session
        .commit_certified_sketch_drag(sketch, &[target])
        .unwrap()
    else {
        panic!("expected certified commit");
    };
    assert_eq!(dragged, vec![SketchEntityId(2)]);
    assert!(changed);
    assert_eq!(session.generation(), initial_gen + 1);
    let committed = session.snapshot().sketches.get(sketch).unwrap().geometry();
    assert!(committed.same_recipe(&preview.geometry));
    assert_eq!(
        committed.point(SketchEntityId(2)).unwrap().position,
        [6., 0.]
    );

    // Undo restores original geometry; redo restores dragged geometry.
    session.undo().unwrap();
    assert_eq!(
        session
            .snapshot()
            .sketches
            .get(sketch)
            .unwrap()
            .geometry()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [4., 0.]
    );
    session.redo().unwrap();
    assert_eq!(
        session
            .snapshot()
            .sketches
            .get(sketch)
            .unwrap()
            .geometry()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [6., 0.]
    );
}

#[test]
fn unit_circle_counterexample_declines_without_mutating_geometry_or_history() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [1., 0.]).unwrap();
    sketch
        .add_circle(SketchEntityId(10), SketchEntityId(1), 1.0)
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::PointOnCircularCurve {
                point: SketchEntityId(2),
                curve: SketchEntityId(10),
            },
        )
        .unwrap();
    let (mut session, id) = session_with_sketch(sketch);
    let initial_gen = session.generation();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [-1., 0.],
    };
    assert!(matches!(
        session
            .preview_certified_sketch_drag(id, &[target])
            .unwrap(),
        SessionSketchDragPreview::Declined(SketchDragDecline::UncertifiedRelation {
            relation: SketchRelationId::Authored(SketchConstraintId(2)),
        })
    ));
    assert!(matches!(
        session.commit_certified_sketch_drag(id, &[target]).unwrap(),
        SessionSketchDragCommit::Declined(SketchDragDecline::UncertifiedRelation {
            relation: SketchRelationId::Authored(SketchConstraintId(2)),
        })
    ));
    assert_eq!(session.generation(), initial_gen);
    assert_eq!(
        session
            .snapshot()
            .sketches
            .get(id)
            .unwrap()
            .geometry()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [1., 0.]
    );
    assert!(session.undo().is_err());
}

#[test]
fn fixed_point_drag_and_cancellation_do_not_push_history() {
    let (mut session, sketch) = session_with_sketch(horizontal_line_sketch());
    let initial_gen = session.generation();
    // Dragging the fixed endpoint p1 produces zero displacement and no history entry.
    let SessionSketchDragCommit::Certified { changed, .. } = session
        .commit_certified_sketch_drag(
            sketch,
            &[SketchPoint2D {
                id: SketchEntityId(1),
                position: [3., 4.],
            }],
        )
        .unwrap()
    else {
        panic!("expected certified zero-displacement result");
    };
    assert!(!changed);
    assert_eq!(session.generation(), initial_gen);
    assert!(session.undo().is_err());

    // Cancellation declines without mutating geometry or history.
    assert!(matches!(
        session
            .commit_certified_sketch_drag_cancellable(
                sketch,
                &[SketchPoint2D {
                    id: SketchEntityId(2),
                    position: [9., 2.],
                }],
                || true,
            )
            .unwrap(),
        SessionSketchDragCommit::Declined(SketchDragDecline::Cancelled)
    ));
    assert_eq!(session.generation(), initial_gen);
    assert_eq!(
        session
            .snapshot()
            .sketches
            .get(sketch)
            .unwrap()
            .geometry()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [4., 0.]
    );
}

#[test]
fn sketch_scale_preview_and_commit_scales_line_endpoints() {
    let (mut session, sketch) = session_with_sketch(horizontal_line_sketch());
    let opts = oblikovati_session::SketchScaleOptions {
        relax_dimensions: true,
        ..Default::default()
    };
    let line = [SketchEntityId(10)];
    let preview = session
        .preview_sketch_scale(sketch, &line, [0., 0.], 2.0, &opts)
        .expect("preview sketch scale");
    assert_eq!(preview.members, line);
    let committed = session
        .scale_sketch_entities(sketch, &line, [0., 0.], 2.0, &opts)
        .expect("commit sketch scale");
    assert_eq!(committed, vec![SketchEntityId(1), SketchEntityId(2)]);
    let p2 = session
        .snapshot()
        .sketches
        .get(sketch)
        .unwrap()
        .geometry()
        .point(SketchEntityId(2))
        .unwrap()
        .position;
    assert!((p2[0] - 8.0).abs() < 1e-6);
}
