// SPDX-License-Identifier: GPL-2.0-only
//! Session-level certified 2D sketch drag: preview/commit parity, undo/redo, and explicit declines.
use oblikovati_api::{types::USER_PARAM, wire::TransactionEventPayload};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::RecipeIdAllocator,
    parameter::ParameterCollection,
    property::DocumentProperties,
    sketch::{
        CertifiedDragKind, PlanarConstraint, Sketch2D, SketchConstraintId, SketchDragDecline,
        SketchEntityId, SketchPlane, SketchPoint2D,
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
    let mut ids = RecipeIdAllocator::default();
    for _ in 0..20 {
        let _ = ids.allocate().unwrap();
    }
    let history = DocumentEditHistory::new(snapshot, ids).unwrap();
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

fn session_with_circle_sketch(
    duplicate_constraint: bool,
) -> (DocumentSession<NoopObserver>, DocumentSketchId) {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters
        .insert_expression(1, "r", USER_PARAM, "1 cm")
        .unwrap();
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
        .add_radius_constraint(2, SketchEntityId(10), 1)
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(3),
            PlanarConstraint::PointOnCircularCurve {
                point: SketchEntityId(2),
                curve: SketchEntityId(10),
            },
        )
        .unwrap();
    if duplicate_constraint {
        sketch
            .add_constraint(
                SketchConstraintId(4),
                PlanarConstraint::PointOnCircularCurve {
                    point: SketchEntityId(2),
                    curve: SketchEntityId(10),
                },
            )
            .unwrap();
    }
    let mut sketches = DocumentSketches::default();
    let id = DocumentSketchId(1);
    sketches
        .add(id, "Sketch1", SketchPlane::xy(), sketch)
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
        parameters,
        properties: DocumentProperties::default(),
    };
    let mut ids = RecipeIdAllocator::default();
    for _ in 0..20 {
        let _ = ids.allocate().unwrap();
    }
    let history = DocumentEditHistory::new(snapshot, ids).unwrap();
    (DocumentSession::new(1, history, NoopObserver), id)
}

#[test]
fn nonlinear_circle_drag_certifies_preview_commit_parity_and_undo_redo() {
    let (mut session, id) = session_with_circle_sketch(false);
    let initial_gen = session.generation();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [0., 2.],
    };
    let SessionSketchDragPreview::Certified(preview) = session
        .preview_certified_sketch_drag(id, &[target])
        .unwrap()
    else {
        panic!("expected nonlinear certified preview");
    };
    assert_eq!(session.generation(), initial_gen);
    assert!(matches!(
        preview.certificate.kind(),
        CertifiedDragKind::LocalStrictMinimum { .. }
    ));
    let preview_pos = preview.geometry.point(SketchEntityId(2)).unwrap().position;
    assert!(preview_pos[0].abs() < 1e-6 && (preview_pos[1] - 1.0).abs() < 1e-6);

    let SessionSketchDragCommit::Certified {
        changed,
        certificate,
        ..
    } = session.commit_certified_sketch_drag(id, &[target]).unwrap()
    else {
        panic!("expected nonlinear certified commit");
    };
    assert!(changed);
    assert_eq!(certificate.kind(), preview.certificate.kind());
    assert_eq!(session.generation(), initial_gen + 1);
    let committed = session.snapshot().sketches.get(id).unwrap().geometry();
    assert!(committed.same_recipe(&preview.geometry));

    session.undo().unwrap();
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
    session.redo().unwrap();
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
        preview_pos
    );
}

#[test]
fn singular_nonlinear_constraint_declines_without_mutating_geometry_or_history() {
    let (mut session, id) = session_with_circle_sketch(true);
    let initial_gen = session.generation();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [0., 1.],
    };
    assert!(matches!(
        session
            .preview_certified_sketch_drag(id, &[target])
            .unwrap(),
        SessionSketchDragPreview::Declined(SketchDragDecline::SingularConstraint { .. })
    ));
    assert!(matches!(
        session.commit_certified_sketch_drag(id, &[target]).unwrap(),
        SessionSketchDragCommit::Declined(SketchDragDecline::SingularConstraint { .. })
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
