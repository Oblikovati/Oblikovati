// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn sketch_with_a_horizontal_line() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let [start, end, line] = [1, 2, 3].map(SketchEntityId);
    sketch.add_point(start, [0., 0.]).unwrap();
    sketch.add_point(end, [4., 0.]).unwrap();
    sketch.add_line(line, [start, end]).unwrap();
    sketch
        .add_constraint(
            oblikovati_model::sketch::SketchConstraintId(1),
            PlanarConstraint::LineHorizontal { line },
        )
        .unwrap();
    sketch
}

#[test]
fn a_horizontal_relation_marks_the_middle_of_its_line() {
    assert_eq!(
        relation_marks(&sketch_with_a_horizontal_line()),
        [RelationMark {
            id: oblikovati_model::sketch::SketchConstraintId(1),
            at: [2., 0.],
            text: "H".to_owned(),
            related: vec![SketchEntityId(3)]
        }]
    );
}

#[test]
fn a_relation_with_no_mark_yet_is_left_out() {
    let sketch = Sketch2D::default();
    assert!(relation_marks(&sketch).is_empty());
}

#[test]
fn parallel_mark_keeps_constraint_and_both_related_lines() {
    let mut sketch = Sketch2D::default();
    for (id, point) in [(1, [0., 0.]), (2, [4., 0.]), (3, [0., 2.]), (4, [4., 2.])] {
        sketch.add_point(SketchEntityId(id), point).unwrap();
    }
    let lines = [SketchEntityId(5), SketchEntityId(6)];
    sketch
        .add_line(lines[0], [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_line(lines[1], [SketchEntityId(3), SketchEntityId(4)])
        .unwrap();
    let id = SketchConstraintId(7);
    sketch
        .add_constraint(
            id,
            PlanarConstraint::Lines {
                lines,
                relation: LineRelation::Parallel,
            },
        )
        .unwrap();
    assert_eq!(
        relation_marks(&sketch),
        [
            RelationMark {
                id,
                at: [1.28, 2.],
                text: "//".into(),
                related: lines.to_vec()
            },
            RelationMark {
                id,
                at: [1.28, 0.],
                text: "//".into(),
                related: lines.to_vec()
            },
        ]
    );
}

#[test]
fn nonparallel_relations_do_not_claim_parallel_hover() {
    for relation in [
        LineRelation::Perpendicular,
        LineRelation::Collinear,
        LineRelation::EqualLength,
    ] {
        assert_ne!(line_relation_text(relation), "//");
    }
}

#[test]
fn axis_relation_parallel_emits_paired_marks_for_line_and_ellipse() {
    let mut sketch = Sketch2D::default();
    for (id, point) in [(1, [0., 0.]), (2, [4., 0.]), (3, [2., 3.])] {
        sketch.add_point(SketchEntityId(id), point).unwrap();
    }
    let line = SketchEntityId(4);
    let ellipse = SketchEntityId(5);
    sketch
        .add_line(line, [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_ellipse(
            oblikovati_model::sketch::SketchEllipse2D::new(
                ellipse,
                SketchEntityId(3),
                [1., 0.],
                [2., 1.],
            )
            .unwrap(),
        )
        .unwrap();
    let id = SketchConstraintId(8);
    sketch
        .add_constraint(
            id,
            PlanarConstraint::AxisRelation {
                axes: [
                    SketchAxisOperand::Line { line },
                    SketchAxisOperand::Ellipse {
                        ellipse,
                        major_axis: true,
                    },
                ],
                perpendicular: false,
            },
        )
        .unwrap();
    let marks = relation_marks(&sketch);
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|m| m.id == id && m.text == "//"));
    assert!(marks.iter().all(|m| m.related == vec![line, ellipse]));
}

#[test]
fn ground_relation_emits_fix_mark_at_first_endpoint() {
    let mut sketch = Sketch2D::default();
    let p1 = SketchEntityId(1);
    let p2 = SketchEntityId(2);
    sketch.add_point(p1, [-1., 0.]).unwrap();
    sketch.add_point(p2, [3., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(9),
            PlanarConstraint::Ground {
                points: vec![
                    oblikovati_model::sketch::SketchPoint2D {
                        id: p1,
                        position: [-1., 0.],
                    },
                    oblikovati_model::sketch::SketchPoint2D {
                        id: p2,
                        position: [3., 0.],
                    },
                ],
            },
        )
        .unwrap();
    let marks = relation_marks(&sketch);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].text, "Fix");
    assert_eq!(marks[0].at, [-1., 0.]);
}

#[test]
fn concentric_emits_paired_marks_sharing_constraint_and_related_curves() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [0., 0.]).unwrap();
    sketch
        .add_circle(SketchEntityId(3), SketchEntityId(1), 1.0)
        .unwrap();
    sketch
        .add_circle(SketchEntityId(4), SketchEntityId(2), 2.0)
        .unwrap();
    let id = SketchConstraintId(9);
    sketch
        .add_constraint(
            id,
            PlanarConstraint::Concentric {
                curves: [SketchEntityId(3), SketchEntityId(4)],
            },
        )
        .unwrap();
    let marks = relation_marks(&sketch);
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|m| m.id == id && m.text == "Con"));
    assert!(
        marks
            .iter()
            .all(|m| m.related == [SketchEntityId(3), SketchEntityId(4)])
    );
    assert_ne!(marks[0].at, marks[1].at);
}
