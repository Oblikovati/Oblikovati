// SPDX-License-Identifier: GPL-2.0-only
//! Placement of geometric-constraint marks in sketch coordinates.
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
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
        .flat_map(|constraint| {
            constraint_marks(geometry, &constraint.relation)
                .into_iter()
                .map(|(at, text, related)| RelationMark {
                    id: constraint.id,
                    at,
                    text: text.into(),
                    related,
                })
        })
        .collect()
}
fn constraint_marks(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
) -> Vec<([f64; 2], &'static str, Vec<SketchEntityId>)> {
    match relation {
        PlanarConstraint::Lines {
            lines,
            relation: LineRelation::Collinear,
        } => {
            let related = lines.to_vec();
            let mut out = Vec::new();
            if let Some(at) = line_fraction(geometry, lines[0], 0.35) {
                out.push((at, "Col", related.clone()));
            }
            if let Some(at) = line_fraction(geometry, lines[1], 0.65) {
                out.push((at, "Col", related));
            }
            out
        }
        PlanarConstraint::AxisCollinear { axes } => {
            let related = vec![axes[0].entity(), axes[1].entity()];
            axes.iter()
                .filter_map(|axis| {
                    let at = axis_collinear_point(geometry, *axis)?;
                    Some((at, "Col", related.clone()))
                })
                .collect()
        }
        _ => relation_mark(geometry, relation).into_iter().collect(),
    }
}
fn axis_collinear_point(
    geometry: &Sketch2D,
    axis: oblikovati_model::sketch::SketchAxisOperand,
) -> Option<[f64; 2]> {
    match axis {
        oblikovati_model::sketch::SketchAxisOperand::Line { line } => {
            line_fraction(geometry, line, 0.25)
        }
        oblikovati_model::sketch::SketchAxisOperand::Ellipse {
            ellipse,
            major_axis,
        } => ellipse_axis_point(geometry, ellipse, major_axis, 0.55),
    }
}
fn ellipse_axis_point(
    geometry: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
    fraction: f64,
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
        center[0] + dir[0] * radius * fraction,
        center[1] + dir[1] * radius * fraction,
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
        PlanarConstraint::Ground { points } => ground_mark(geometry, points)?,
        PlanarConstraint::EllipseAxisAlignment {
            ellipse,
            major_axis,
            vertical,
        } => {
            let at = ellipse_axis_point(geometry, *ellipse, *major_axis, 0.55)?;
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
        PlanarConstraint::CircularTangent { curves, contact } => (
            circular_tangent_point(geometry, *curves, *contact)?,
            "T",
            curves.to_vec(),
        ),
        _ => return None,
    };
    Some((at, text, related))
}
fn ground_mark(
    geometry: &Sketch2D,
    points: &[oblikovati_model::sketch::SketchPoint2D],
) -> Option<([f64; 2], &'static str, Vec<SketchEntityId>)> {
    let first = points.first()?;
    if let Some(circle) = geometry
        .circles()
        .iter()
        .find(|circle| points.iter().any(|p| p.id == circle.center))
    {
        let center = point_at(geometry, circle.center)?;
        let offset = circle.radius * std::f64::consts::FRAC_1_SQRT_2;
        return Some((
            [center[0] + offset, center[1] + offset],
            "Fix",
            vec![circle.id],
        ));
    }
    let at = point_at(geometry, first.id)?;
    Some((at, "Fix", points.iter().map(|p| p.id).collect()))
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
    if let Ok(ellipse) = geometry.ellipse(curve) {
        let a = point_at(geometry, line_ends[0])?;
        let b = point_at(geometry, line_ends[1])?;
        let c = point_at(geometry, ellipse.center())?;
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy);
        if len > f64::EPSILON {
            let n = [-dy / len, dx / len];
            let s = n[0] * (c[0] - a[0]) + n[1] * (c[1] - a[1]);
            let m = if s >= 0.0 { [-n[0], -n[1]] } else { n };
            let u = ellipse.major_axis();
            let v = [-u[1], u[0]];
            let [ra, rb] = ellipse.radii();
            let mu = m[0] * u[0] + m[1] * u[1];
            let mv = m[0] * v[0] + m[1] * v[1];
            let h = (ra * ra * mu * mu + rb * rb * mv * mv).sqrt();
            if h > f64::EPSILON {
                return Some([
                    c[0] + (ra * ra * mu * u[0] + rb * rb * mv * v[0]) / h,
                    c[1] + (ra * ra * mu * u[1] + rb * rb * mv * v[1]) / h,
                ]);
            }
        }
    }
    line_middle(geometry, line)
}
fn circular_center_radius(geometry: &Sketch2D, curve: SketchEntityId) -> Option<([f64; 2], f64)> {
    if let Ok(circle) = geometry.circle(curve) {
        return Some((point_at(geometry, circle.center)?, circle.radius));
    }
    let arc = geometry.arc(curve).ok()?;
    let center = point_at(geometry, arc.center)?;
    let start = point_at(geometry, arc.start)?;
    Some((center, (start[0] - center[0]).hypot(start[1] - center[1])))
}
fn circular_tangent_point(
    geometry: &Sketch2D,
    curves: [SketchEntityId; 2],
    contact: oblikovati_model::sketch::CircleContact,
) -> Option<[f64; 2]> {
    if let (Ok(first), Ok(second)) = (geometry.arc(curves[0]), geometry.arc(curves[1]))
        && let Some(point) = shared_or_coincident_point(
            geometry,
            &[first.start, first.end],
            &[second.start, second.end],
        )
    {
        return point_at(geometry, point);
    }
    let (c1, r1) = circular_center_radius(geometry, curves[0])?;
    let (c2, _r2) = circular_center_radius(geometry, curves[1])?;
    let dx = c2[0] - c1[0];
    let dy = c2[1] - c1[1];
    let dist = dx.hypot(dy);
    if dist > f64::EPSILON {
        let sign = match contact {
            oblikovati_model::sketch::CircleContact::SecondContainsFirst => -1.0,
            _ => 1.0,
        };
        return Some([c1[0] + sign * dx / dist * r1, c1[1] + sign * dy / dist * r1]);
    }
    Some([(c1[0] + c2[0]) * 0.5, (c1[1] + c2[1]) * 0.5])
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
fn line_fraction(geometry: &Sketch2D, line: SketchEntityId, t: f64) -> Option<[f64; 2]> {
    let [start, end] = geometry.line(line).ok()?.endpoints;
    let (start, end) = (point_at(geometry, start)?, point_at(geometry, end)?);
    Some([
        start[0] + (end[0] - start[0]) * t,
        start[1] + (end[1] - start[1]) * t,
    ])
}
fn line_middle(geometry: &Sketch2D, line: SketchEntityId) -> Option<[f64; 2]> {
    line_fraction(geometry, line, 0.5)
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
            [RelationMark {
                id,
                at: [2., 0.],
                text: "//".into(),
                related: lines.to_vec()
            }]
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
    fn collinear_lines_and_ellipse_axis_emit_paired_marks() {
        use oblikovati_model::sketch::{SketchAxisOperand, SketchEllipse2D};
        let mut s = Sketch2D::default();
        for (i, p) in [
            (1, [0., 0.]),
            (2, [4., 0.]),
            (3, [1., 0.]),
            (4, [5., 0.]),
            (5, [2., 0.]),
        ] {
            s.add_point(SketchEntityId(i), p).unwrap();
        }
        let (l1, l2, el) = (SketchEntityId(10), SketchEntityId(11), SketchEntityId(12));
        s.add_line(l1, [SketchEntityId(1), SketchEntityId(2)])
            .unwrap();
        s.add_line(l2, [SketchEntityId(3), SketchEntityId(4)])
            .unwrap();
        s.add_ellipse(SketchEllipse2D::new(el, SketchEntityId(5), [1., 0.], [2., 1.]).unwrap())
            .unwrap();
        let line_rel = PlanarConstraint::Lines {
            lines: [l1, l2],
            relation: LineRelation::Collinear,
        };
        let axis_rel = PlanarConstraint::AxisCollinear {
            axes: [
                SketchAxisOperand::Line { line: l1 },
                SketchAxisOperand::Ellipse {
                    ellipse: el,
                    major_axis: true,
                },
            ],
        };
        s.add_constraint(SketchConstraintId(20), line_rel).unwrap();
        s.add_constraint(SketchConstraintId(21), axis_rel).unwrap();
        let marks = relation_marks(&s);
        let lp: Vec<_> = marks
            .iter()
            .filter(|m| m.id == SketchConstraintId(20))
            .collect();
        let ap: Vec<_> = marks
            .iter()
            .filter(|m| m.id == SketchConstraintId(21))
            .collect();
        assert!(lp.len() == 2 && lp.iter().all(|m| m.text == "Col") && lp[0].at != lp[1].at);
        assert!(
            ap.len() == 2
                && ap
                    .iter()
                    .all(|m| m.text == "Col" && m.related == vec![l1, el])
        );
    }
}
