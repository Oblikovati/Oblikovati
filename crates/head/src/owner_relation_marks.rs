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
        PlanarConstraint::Symmetric { elements, axis } => {
            extra::symmetric_marks(geometry, id, *elements, *axis)
        }
        PlanarConstraint::Concentric { curves } => curves
            .iter()
            .enumerate()
            .filter_map(|(index, curve)| {
                let at = concentric_mark_point(geometry, *curve, index)?;
                Some(RelationMark {
                    id,
                    at,
                    text: "Con".into(),
                    related: curves.to_vec(),
                })
            })
            .collect(),
        PlanarConstraint::EqualRadius { curves } => curves
            .iter()
            .filter_map(|curve| {
                Some(RelationMark {
                    id,
                    at: concentric_mark_point(geometry, *curve, 1)?,
                    text: "=".into(),
                    related: curves.to_vec(),
                })
            })
            .collect(),
        PlanarConstraint::Lines {
            lines,
            relation:
                LineRelation::Parallel | LineRelation::Perpendicular | LineRelation::EqualLength,
        } => {
            let text = match relation {
                PlanarConstraint::Lines {
                    relation: LineRelation::Perpendicular,
                    ..
                } => "Perp",
                PlanarConstraint::Lines {
                    relation: LineRelation::EqualLength,
                    ..
                } => "=",
                _ => "//",
            };
            let t = if matches!(
                relation,
                PlanarConstraint::Lines {
                    relation: LineRelation::Parallel,
                    ..
                }
            ) {
                0.32
            } else {
                0.5
            };
            let related = lines.to_vec();
            [lines[1], lines[0]]
                .into_iter()
                .filter_map(|line| {
                    Some(RelationMark {
                        id,
                        at: line_fraction(geometry, line, t)?,
                        text: text.into(),
                        related: related.clone(),
                    })
                })
                .collect()
        }
        PlanarConstraint::Lines {
            lines,
            relation: LineRelation::Collinear,
        } => {
            let related = lines.to_vec();
            [(lines[0], 0.35), (lines[1], 0.65)]
                .into_iter()
                .filter_map(|(line, t)| {
                    Some(RelationMark {
                        id,
                        at: line_fraction(geometry, line, t)?,
                        text: "Col".into(),
                        related: related.clone(),
                    })
                })
                .collect()
        }
        PlanarConstraint::AxisCollinear { axes } => {
            let related = vec![axes[0].entity(), axes[1].entity()];
            axes.iter()
                .filter_map(|axis| {
                    let at = match *axis {
                        SketchAxisOperand::Line { line } => line_fraction(geometry, line, 0.25)?,
                        SketchAxisOperand::Ellipse {
                            ellipse,
                            major_axis,
                        } => ellipse_axis_mark(geometry, ellipse, major_axis)?,
                    };
                    Some(RelationMark {
                        id,
                        at,
                        text: "Col".into(),
                        related: related.clone(),
                    })
                })
                .collect()
        }
        PlanarConstraint::AxisRelation {
            axes,
            perpendicular,
        } => {
            let text = if *perpendicular { "Perp" } else { "//" };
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
        SketchAxisOperand::Line { line } => line_fraction(geometry, line, 0.32),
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
fn concentric_mark_point(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    index: usize,
) -> Option<[f64; 2]> {
    if let Ok(circle) = geometry.circle(curve) {
        let center = point_at(geometry, circle.center)?;
        let angle = if index == 0 {
            std::f64::consts::FRAC_PI_4
        } else {
            3.0 * std::f64::consts::FRAC_PI_4
        };
        return Some([
            center[0] + circle.radius * angle.cos(),
            center[1] + circle.radius * angle.sin(),
        ]);
    }
    if let Ok(ellipse) = geometry.ellipse(curve) {
        let center = point_at(geometry, ellipse.center())?;
        let [u, v] = ellipse.major_axis();
        let [major_r, _] = ellipse.radii();
        let sign = if index == 0 { -1.0 } else { 1.0 };
        return Some([
            center[0] + sign * u * major_r,
            center[1] + sign * v * major_r,
        ]);
    }
    if let Ok(arc) = geometry.arc(curve) {
        let center = point_at(geometry, arc.center)?;
        let start = point_at(geometry, arc.start)?;
        let end = point_at(geometry, arc.end)?;
        let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
        let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
        let r = (start[0] - center[0]).hypot(start[1] - center[1]);
        let sweep = if arc.counter_clockwise {
            (a1 - a0).rem_euclid(std::f64::consts::TAU)
        } else {
            -((a0 - a1).rem_euclid(std::f64::consts::TAU))
        };
        let mid = a0 + sweep * 0.5;
        return Some([center[0] + r * mid.cos(), center[1] + r * mid.sin()]);
    }
    None
}
fn relation_mark(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
) -> Option<([f64; 2], &'static str, Vec<SketchEntityId>)> {
    let (at, text, related) = match relation {
        PlanarConstraint::Coincident { points } => {
            (point_at(geometry, points[0])?, "C", points.to_vec())
        }
        PlanarConstraint::PointOnLine { point, line } => {
            (point_at(geometry, *point)?, "C", vec![*point, *line])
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
        PlanarConstraint::CircularTangent { curves, contact } => (
            circular_tangent_point(geometry, *curves, *contact)?,
            "T",
            curves.to_vec(),
        ),
        PlanarConstraint::Smooth { curves } => {
            let junction = geometry.smooth_junction(*curves)?;
            (
                point_at(geometry, junction.endpoints[0])?,
                "G2",
                curves.to_vec(),
            )
        }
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
    if let Some(line) = geometry.lines().iter().find(|line| {
        line.endpoints
            .iter()
            .all(|end| points.iter().any(|p| p.id == *end))
    }) {
        let at = line_middle(geometry, line.id)?;
        return Some((at, "Fix", vec![line.id]));
    }
    let at = point_at(geometry, first.id)?;
    Some((at, "Fix", points.iter().map(|p| p.id).collect()))
}

pub(super) fn is_fix_constraint(geometry: &Sketch2D, id: SketchConstraintId) -> bool {
    geometry.constraints().iter().any(|c| {
        c.id == id
            && matches!(
                c.relation,
                PlanarConstraint::Fix { .. }
                    | PlanarConstraint::Ground { .. }
                    | PlanarConstraint::FixCircle { .. }
            )
    })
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
    let endpoints = geometry.line(line).ok()?.endpoints;
    let a = point_at(geometry, endpoints[0])?;
    let b = point_at(geometry, endpoints[1])?;
    Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
}
fn line_middle(geometry: &Sketch2D, line: SketchEntityId) -> Option<[f64; 2]> {
    line_fraction(geometry, line, 0.5)
}

#[path = "owner_relation_marks_extra.rs"]
mod extra;
pub(super) use self::extra::{cancels_pick, left_press};

#[cfg(test)]
#[path = "owner_relation_marks_tests.rs"]
mod tests;
