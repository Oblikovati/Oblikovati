// SPDX-License-Identifier: GPL-2.0-only
//! Owner-level 2D sketch direct point drag: certified preview/commit parity, cancel, undo/redo, and declines.
use super::{slot_input::deliver, *};
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::RecipeReservations,
    sketch::{PlanarConstraint, Sketch2D, SketchEntityId},
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
};

fn edit_owner_with_sketch(
    build: impl FnOnce(
        &mut Sketch2D,
        DocumentSketchId,
        &mut RecipeReservations<'_>,
    ) -> (SketchEntityId, SketchEntityId),
) -> (
    TestOwner,
    u64,
    DocumentSketchId,
    SketchEntityId,
    SketchEntityId,
) {
    let (mut owner, awake) = owner();
    let document = create(&mut owner, &awake);
    owner.edit_sketch_from_gui(true).unwrap();
    let sketch = owner.active_sketch_edit().unwrap().sketch;
    let (p1, p2) = owner
        .files
        .commands(document)
        .unwrap()
        .run("Seed Sketch", |snapshot, ids| {
            let mut geometry = snapshot.sketches.get(sketch)?.geometry().clone();
            let (p1, p2) = build(&mut geometry, sketch, ids);
            snapshot.sketches.replace_geometry(sketch, geometry)?;
            Ok::<_, oblikovati_model::sketch::SketchError>((p1, p2))
        })
        .unwrap();
    (owner, document, sketch, p1, p2)
}

fn press(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn release(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn escape() -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Key {
        key: ViewportKey::Cancel,
        pressed: true,
    })
}

fn build_horizontal_sketch(
    sketch: &mut Sketch2D,
    sketch_id: DocumentSketchId,
    ids: &mut RecipeReservations<'_>,
) -> (SketchEntityId, SketchEntityId) {
    let p1 = ids.allocate_sketch_entity().unwrap();
    let p2 = ids.allocate_sketch_entity().unwrap();
    let line = ids.allocate_sketch_entity().unwrap();
    let c1 = ids.allocate_sketch_constraint(sketch_id).unwrap();
    let c2 = ids.allocate_sketch_constraint(sketch_id).unwrap();
    sketch.add_point(p1, [0., 0.]).unwrap();
    sketch.add_point(p2, [40., 0.]).unwrap();
    sketch.add_line(line, [p1, p2]).unwrap();
    sketch
        .add_constraint(
            c1,
            PlanarConstraint::Fix {
                point: p1,
                position: [0., 0.],
            },
        )
        .unwrap();
    sketch
        .add_constraint(c2, PlanarConstraint::Horizontal { points: [p1, p2] })
        .unwrap();
    (p1, p2)
}

fn point_pos(
    owner: &TestOwner,
    document: u64,
    sketch: DocumentSketchId,
    id: SketchEntityId,
) -> [f64; 2] {
    owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .snapshot()
        .sketches
        .get(sketch)
        .unwrap()
        .geometry()
        .point(id)
        .unwrap()
        .position
}

#[test]
fn fixed_horizontal_line_direct_drag_previews_commits_and_undoes() {
    let (mut owner, document, sketch, p1, p2) = edit_owner_with_sketch(build_horizontal_sketch);
    let initial_gen = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation();

    deliver(&mut owner, &[press([40, 0]), motion([60, 30])]);
    let Some(ViewportSketchPreview::Resolved { geometry, .. }) = owner.sketch_preview() else {
        panic!("expected certified drag preview during motion");
    };
    assert_eq!(geometry.point(p1).unwrap().position, [0., 0.]);
    assert_eq!(geometry.point(p2).unwrap().position, [60., 0.]);
    // Geometry and history remain untouched until release.
    assert_eq!(point_pos(&owner, document, sketch, p2), [40., 0.]);
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        initial_gen
    );

    deliver(&mut owner, &[release([60, 30])]);
    assert!(owner.sketch_preview().is_none());
    assert_eq!(point_pos(&owner, document, sketch, p1), [0., 0.]);
    assert_eq!(point_pos(&owner, document, sketch, p2), [60., 0.]);
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        initial_gen + 1
    );

    owner.files.commands(document).unwrap().undo().unwrap();
    assert_eq!(point_pos(&owner, document, sketch, p2), [40., 0.]);
    owner.files.commands(document).unwrap().redo().unwrap();
    assert_eq!(point_pos(&owner, document, sketch, p2), [60., 0.]);
}

#[test]
fn escape_cancels_point_drag_without_mutating_geometry_or_history() {
    let (mut owner, document, sketch, _p1, p2) = edit_owner_with_sketch(build_horizontal_sketch);
    let initial_gen = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation();

    deliver(&mut owner, &[press([40, 0]), motion([70, 20])]);
    assert!(owner.sketch_preview().is_some());
    deliver(&mut owner, &[escape(), release([70, 20])]);
    assert!(owner.sketch_preview().is_none());
    assert_eq!(point_pos(&owner, document, sketch, p2), [40., 0.]);
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        initial_gen
    );
}

#[test]
fn unit_circle_direct_drag_declines_without_preview_or_history_mutation() {
    let (mut owner, document, id, _p1, p2) = edit_owner_with_sketch(|sketch, sketch_id, ids| {
        let p1 = ids.allocate_sketch_entity().unwrap();
        let p2 = ids.allocate_sketch_entity().unwrap();
        let circle = ids.allocate_sketch_entity().unwrap();
        let c1 = ids.allocate_sketch_constraint(sketch_id).unwrap();
        let c2 = ids.allocate_sketch_constraint(sketch_id).unwrap();
        sketch.add_point(p1, [0., 0.]).unwrap();
        sketch.add_point(p2, [10., 0.]).unwrap();
        sketch.add_circle(circle, p1, 10.0).unwrap();
        sketch
            .add_constraint(
                c1,
                PlanarConstraint::Fix {
                    point: p1,
                    position: [0., 0.],
                },
            )
            .unwrap();
        sketch
            .add_constraint(
                c2,
                PlanarConstraint::PointOnCircularCurve {
                    point: p2,
                    curve: circle,
                },
            )
            .unwrap();
        (p1, p2)
    });
    let initial_gen = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation();

    deliver(&mut owner, &[press([10, 0]), motion([-10, 0])]);
    assert!(owner.sketch_preview().is_none());
    deliver(&mut owner, &[release([-10, 0])]);
    assert!(owner.sketch_preview().is_none());
    assert_eq!(point_pos(&owner, document, id, p2), [10., 0.]);
    assert_eq!(
        owner
            .documents()
            .workspace()
            .session(document)
            .unwrap()
            .generation(),
        initial_gen
    );
}
