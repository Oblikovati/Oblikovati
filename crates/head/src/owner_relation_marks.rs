// SPDX-License-Identifier: GPL-2.0-only
//! Placement of geometric-constraint marks in sketch coordinates.
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchAxisOperand, SketchConstraintId, SketchEntityId,
};

#[derive(Debug, PartialEq)]
pub(in crate::owner) struct RelationMark {
    pub id: SketchConstraintId,
    pub at: [f64; 2],
    pub text: String,
    pub related: Vec<SketchEntityId>,
}

pub(in crate::owner) fn origin_projection_marks(
    sketch: &oblikovati_model::document_sketch::PlacedSketch,
) -> Vec<RelationMark> {
    sketch
        .point_projections()
        .iter()
        .filter_map(|projection| {
            let at = point_at(sketch.geometry(), projection.anchor)?;
            Some(RelationMark {
                id: SketchConstraintId(0),
                at,
                text: "Proj".into(),
                related: Vec::new(),
            })
        })
        .collect()
}

pub(in crate::owner) fn relation_marks(geometry: &Sketch2D) -> Vec<RelationMark> {
    geometry
        .constraints()
        .iter()
        .flat_map(|constraint| relation_marks_for(geometry, constraint.id, &constraint.relation))
        .collect()
}
fn relation_marks_for(
    geometry: &Sketch2D,
    id: SketchConstraintId,
    relation: &PlanarConstraint,
) -> Vec<RelationMark> {
    match relation {
        PlanarConstraint::Lines {
            lines,
            relation: LineRelation::Parallel,
        } => {
            let related = lines.to_vec();
            [lines[1], lines[0]]
                .into_iter()
                .filter_map(|line| {
                    Some(RelationMark {
                        id,
                        at: line_middle(geometry, line)?,
                        text: "//".into(),
                        related: related.clone(),
                    })
                })
                .collect()
        }
        PlanarConstraint::AxisRelation {
            axes,
            perpendicular,
        } => {
            let text = if *perpendicular { "⊥" } else { "//" };
            let related = vec![axes[0].entity(), axes[1].entity()];
            [axes[1], axes[0]]
                .into_iter()
                .filter_map(|axis| {
                    Some(RelationMark {
                        id,
                        at: axis_mark_point(geometry, axis)?,
                        text: text.into(),
                        related: related.clone(),
                    })
                })
                .collect()
        }
        _ => relation_mark(geometry, relation)
            .map(|(at, text, related)| RelationMark {
                id,
                at,
                text: text.into(),
                related,
            })
            .into_iter()
            .collect(),
    }
}
fn axis_mark_point(geometry: &Sketch2D, axis: SketchAxisOperand) -> Option<[f64; 2]> {
    match axis {
        SketchAxisOperand::Line { line } => line_middle(geometry, line),
        SketchAxisOperand::Ellipse {
            ellipse,
            major_axis,
        } => ellipse_axis_mark(geometry, ellipse, major_axis),
    }
}
fn ellipse_axis_mark(
    geometry: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
) -> Option<[f64; 2]> {
    let shape = geometry.ellipse(ellipse).ok()?;
    let center = point_at(geometry, shape.center())?;
    let [u, v] = shape.major_axis();
    let [major_r, minor_r] = shape.radii();
    let (dir, radius) = if major_axis {
        ([u, v], major_r)
    } else {
        ([-v, u], minor_r)
    };
    Some([
        center[0] + dir[0] * radius * 0.55,
        center[1] + dir[1] * radius * 0.55,
    ])
}
fn relation_mark(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
) -> Option<([f64; 2], &'static str, Vec<SketchEntityId>)> {
    let (at, text, related) = match relation {
        PlanarConstraint::Coincident { points } => {
            (point_at(geometry, points[0])?, "C", points.to_vec())
        }
        PlanarConstraint::Fix { point, .. } => (point_at(geometry, *point)?, "Fix", vec![*point]),
        PlanarConstraint::FixCircle { circle, .. } => {
            let shape = geometry.circle(*circle).ok()?;
            let center = point_at(geometry, shape.center)?;
            let offset = shape.radius * std::f64::consts::FRAC_1_SQRT_2;
            (
                [center[0] + offset, center[1] + offset],
                "Fix",
                vec![*circle],
            )
        }
        PlanarConstraint::Ground { points } => {
            let first = points.first()?;
            let at = point_at(geometry, first.id).unwrap_or(first.position);
            let related = points.iter().map(|point| point.id).collect();
            (at, "Fix", related)
        }
        PlanarConstraint::EllipseAxisAlignment {
            ellipse,
            major_axis,
            vertical,
        } => {
            let at = ellipse_axis_mark(geometry, *ellipse, *major_axis)?;
            let text = if *vertical { "V" } else { "H" };
            (at, text, vec![*ellipse])
        }
        PlanarConstraint::LineHorizontal { line } => {
            (line_middle(geometry, *line)?, "H", vec![*line])
        }
        PlanarConstraint::LineVertical { line } => {
            (line_middle(geometry, *line)?, "V", vec![*line])
        }
        PlanarConstraint::Horizontal { points } => {
            (point_pair_middle(geometry, *points)?, "H", points.to_vec())
        }
        PlanarConstraint::Vertical { points } => {
            (point_pair_middle(geometry, *points)?, "V", points.to_vec())
        }
        PlanarConstraint::Lines {
            lines,
            relation: LineRelation::Parallel,
        } => (line_middle(geometry, lines[0])?, "//", lines.to_vec()),
        PlanarConstraint::Lines { lines, relation } => (
            line_middle(geometry, lines[0])?,
            line_relation_text(*relation),
            lines.to_vec(),
        ),
        PlanarConstraint::LineTangent { line, curve, .. } => (
            line_tangent_point(geometry, *line, *curve)?,
            "T",
            vec![*line, *curve],
        ),
        PlanarConstraint::CircularTangent { curves, .. } => (
            circular_tangent_point(geometry, *curves)?,
            "T",
            curves.to_vec(),
        ),
        _ => return None,
    };
    Some((at, text, related))
}
fn line_tangent_point(
    geometry: &Sketch2D,
    line: SketchEntityId,
    curve: SketchEntityId,
) -> Option<[f64; 2]> {
    let line_ends = geometry.line(line).ok()?.endpoints;
    if let Ok(arc) = geometry.arc(curve) {
        let arc_ends = [arc.start, arc.end];
        if let Some(point) = shared_or_coincident_point(geometry, &line_ends, &arc_ends) {
            return point_at(geometry, point);
        }
    }
    line_middle(geometry, line)
}
fn circular_tangent_point(geometry: &Sketch2D, curves: [SketchEntityId; 2]) -> Option<[f64; 2]> {
    if let (Ok(first), Ok(second)) = (geometry.arc(curves[0]), geometry.arc(curves[1]))
        && let Some(point) = shared_or_coincident_point(
            geometry,
            &[first.start, first.end],
            &[second.start, second.end],
        )
    {
        return point_at(geometry, point);
    }
    let first = geometry
        .arc(curves[0])
        .ok()
        .and_then(|arc| point_at(geometry, arc.center))?;
    let second = geometry
        .arc(curves[1])
        .ok()
        .and_then(|arc| point_at(geometry, arc.center))?;
    Some([(first[0] + second[0]) * 0.5, (first[1] + second[1]) * 0.5])
}
fn shared_or_coincident_point(
    geometry: &Sketch2D,
    first: &[SketchEntityId; 2],
    second: &[SketchEntityId; 2],
) -> Option<SketchEntityId> {
    if let Some(&id) = first.iter().find(|id| second.contains(id)) {
        return Some(id);
    }
    for constraint in geometry.constraints() {
        let PlanarConstraint::Coincident { points: [a, b] } = constraint.relation else {
            continue;
        };
        if first.contains(&a) && second.contains(&b) {
            return Some(a);
        }
        if first.contains(&b) && second.contains(&a) {
            return Some(b);
        }
    }
    None
}
fn line_relation_text(relation: LineRelation) -> &'static str {
    match relation {
        LineRelation::Parallel => "//",
        LineRelation::Perpendicular => "⊥",
        LineRelation::Collinear => "Col",
        LineRelation::EqualLength => "=",
    }
}
fn point_at(geometry: &Sketch2D, point: SketchEntityId) -> Option<[f64; 2]> {
    geometry.point(point).ok().map(|point| point.position)
}
fn point_pair_middle(geometry: &Sketch2D, points: [SketchEntityId; 2]) -> Option<[f64; 2]> {
    let (first, second) = (
        point_at(geometry, points[0])?,
        point_at(geometry, points[1])?,
    );
    Some([(first[0] + second[0]) * 0.5, (first[1] + second[1]) * 0.5])
}
fn line_middle(geometry: &Sketch2D, line: SketchEntityId) -> Option<[f64; 2]> {
    let [start, end] = geometry.line(line).ok()?.endpoints;
    let (start, end) = (point_at(geometry, start)?, point_at(geometry, end)?);
    Some([(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5])
}

pub(super) fn cancels_pick(event: oblikovati_viewport::ViewportEvent) -> bool {
    use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey};
    matches!(
        event,
        ViewportEvent::Input(
            ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            } | ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            }
        )
    )
}

pub(super) fn left_press(event: oblikovati_viewport::ViewportEvent) -> Option<[i32; 2]> {
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) => Some(position),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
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
                    at: [2., 2.],
                    text: "//".into(),
                    related: lines.to_vec()
                },
                RelationMark {
                    id,
                    at: [2., 0.],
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
}
