// SPDX-License-Identifier: GPL-2.0-only
//! Marks that show the geometric relations of a sketch beside its geometry.

use super::anchors::{
    between, circular, half_axis, line_ends, on_axis, on_ellipse_axis, on_entity, on_line,
    on_round_curve, point_at, toward,
};
use crate::sketch::{
    CircleContact, LineRelation, PlanarConstraint, Sketch2D, SketchAxisOperand, SketchConstraint,
    SketchEntityId, SketchPoint2D,
};
use oblikovati_foundation::SketchConstraintId;

type Point = [f64; 2];

/// Marks of different relations on one line stand at different parts of it.
const PARALLEL_PART: f64 = 0.32;
const COLLINEAR_PARTS: [f64; 2] = [0.35, 0.65];
const AXIS_COLLINEAR_PART: f64 = 0.25;
const SYMMETRY_AXIS_PART: f64 = 0.35;

/// One relation: its text, the places where the text stands, and the entities it holds together.
#[derive(Debug, PartialEq)]
pub(super) struct RelationMark {
    pub text: &'static str,
    pub places: Vec<Point>,
    pub related: Vec<SketchEntityId>,
}

/// The axis that a relation of an ellipse holds, from the center to one end. Without it, the mark
/// of the relation does not tell which of the two axes is level.
pub(crate) fn held_axis(sketch: &Sketch2D, relation: SketchConstraintId) -> Option<[[f64; 2]; 2]> {
    let mut relations = sketch.constraints().iter();
    match &relations.find(|row| row.id == relation)?.relation {
        PlanarConstraint::EllipseAxisAlignment {
            ellipse,
            major_axis,
            ..
        } => half_axis(sketch, *ellipse, *major_axis),
        _ => None,
    }
}

impl RelationMark {
    fn at(text: &'static str, place: Option<Point>, related: &[SketchEntityId]) -> Self {
        Self::on_each(text, [place], related)
    }

    /// A place on geometry that the sketch cannot measure is left out.
    fn on_each(
        text: &'static str,
        places: impl IntoIterator<Item = Option<Point>>,
        related: &[SketchEntityId],
    ) -> Self {
        Self {
            text,
            places: places.into_iter().flatten().collect(),
            related: related.to_vec(),
        }
    }
}

/// True for the relations with which the user fixed geometry; their marks are always visible.
///
/// Each new sketch has a grounded point at its origin. A permanent mark there tells nothing.
pub(super) fn is_fix(relation: &PlanarConstraint) -> bool {
    use PlanarConstraint::{Fix, FixCircle, Ground};
    match relation {
        Fix { .. } | FixCircle { .. } => true,
        Ground { points } => !matches!(points.as_slice(), [only] if only.position == [0.0; 2]),
        _ => false,
    }
}

/// The mark of a geometric relation. A dimension has a label and no mark.
pub(super) fn relation_mark(sketch: &Sketch2D, row: &SketchConstraint) -> Option<RelationMark> {
    point_mark(sketch, &row.relation)
        .or_else(|| direction_mark(sketch, &row.relation))
        .or_else(|| curve_mark(sketch, &row.relation))
}

fn point_mark(sketch: &Sketch2D, relation: &PlanarConstraint) -> Option<RelationMark> {
    use PlanarConstraint as R;
    let on = |text, point, other: SketchEntityId| {
        RelationMark::at(text, point_at(sketch, point), &[point, other])
    };
    Some(match relation {
        R::Coincident { points: [a, b] } => on("C", *a, *b),
        R::PointOnLine { point, line } => on("C", *point, *line),
        R::PointOnCircularCurve { point, curve } => on("C", *point, *curve),
        R::Midpoint { point, line } => on("Mid", *point, *line),
        R::ArcMidpoint { point, arc } => on("Mid", *point, *arc),
        R::Fix { point, .. } => RelationMark::at("Fix", point_at(sketch, *point), &[*point]),
        R::FixCircle { circle, .. } => {
            RelationMark::at("Fix", on_entity(sketch, *circle), &[*circle])
        }
        R::Ground { points } => ground_mark(sketch, points),
        _ => return None,
    })
}

/// A ground relation lists points; the mark stands on the circle or the line that they define. A
/// spline has a mark at each of its points.
fn ground_mark(sketch: &Sketch2D, points: &[SketchPoint2D]) -> RelationMark {
    let grounded = |id: SketchEntityId| points.iter().any(|point| point.id == id);
    let mut circles = sketch.circles().iter();
    let mut lines = sketch.lines().iter();
    let circle = circles.find(|circle| grounded(circle.center));
    let line = lines.find(|line| line.endpoints.iter().all(|end| grounded(*end)));
    let owner = circle.map(|item| item.id).or(line.map(|item| item.id));
    if let Some(owner) = owner {
        return RelationMark::at("Fix", on_entity(sketch, owner), &[owner]);
    }
    let ids: Vec<_> = points.iter().map(|point| point.id).collect();
    let mut splines = sketch.splines().iter();
    let places = match splines.any(|spline| spline.points().contains(&ids[0])) {
        // The user must see each fit point that cannot move.
        true => ids.len(),
        false => 1,
    };
    let places = ids[..places].iter().map(|id| point_at(sketch, *id));
    RelationMark::on_each("Fix", places, &ids)
}

fn direction_mark(sketch: &Sketch2D, relation: &PlanarConstraint) -> Option<RelationMark> {
    use PlanarConstraint as R;
    let on_middle = |text, line| RelationMark::at(text, on_line(sketch, line, 0.5), &[line]);
    Some(match relation {
        R::LineHorizontal { line } => on_middle("H", *line),
        R::LineVertical { line } => on_middle("V", *line),
        R::Horizontal { points } => RelationMark::at("H", pair_middle(sketch, *points), points),
        R::Vertical { points } => RelationMark::at("V", pair_middle(sketch, *points), points),
        R::Lines { lines, relation } => lines_mark(sketch, *lines, *relation),
        _ => return axis_direction_mark(sketch, relation),
    })
}

fn axis_direction_mark(sketch: &Sketch2D, relation: &PlanarConstraint) -> Option<RelationMark> {
    match relation {
        PlanarConstraint::EllipseAxisAlignment {
            ellipse,
            major_axis,
            vertical,
        } => Some(ellipse_axis_mark(sketch, *ellipse, *major_axis, *vertical)),
        PlanarConstraint::AxisCollinear { axes } => {
            Some(axes_mark(sketch, "Col", *axes, AXIS_COLLINEAR_PART))
        }
        PlanarConstraint::AxisRelation {
            axes,
            perpendicular,
        } => {
            let text = if *perpendicular { "Perp" } else { "//" };
            Some(axes_mark(sketch, text, *axes, PARALLEL_PART))
        }
        _ => None,
    }
}

fn ellipse_axis_mark(
    sketch: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
    vertical: bool,
) -> RelationMark {
    let place = on_ellipse_axis(sketch, ellipse, major_axis);
    RelationMark::at(if vertical { "V" } else { "H" }, place, &[ellipse])
}

fn lines_mark(
    sketch: &Sketch2D,
    lines: [SketchEntityId; 2],
    relation: LineRelation,
) -> RelationMark {
    let (text, parts) = match relation {
        LineRelation::Parallel => ("//", [PARALLEL_PART; 2]),
        LineRelation::Perpendicular => ("Perp", [0.5; 2]),
        LineRelation::EqualLength => ("=", [0.5; 2]),
        LineRelation::Collinear => ("Col", COLLINEAR_PARTS),
    };
    let places = [0, 1].map(|index| on_line(sketch, lines[index], parts[index]));
    RelationMark::on_each(text, places, &lines)
}

fn axes_mark(
    sketch: &Sketch2D,
    text: &'static str,
    axes: [SketchAxisOperand; 2],
    part: f64,
) -> RelationMark {
    let places = axes.map(|axis| on_axis(sketch, axis, part));
    RelationMark::on_each(text, places, &axes.map(|axis| axis.entity()))
}

fn curve_mark(sketch: &Sketch2D, relation: &PlanarConstraint) -> Option<RelationMark> {
    use PlanarConstraint as R;
    Some(match relation {
        R::Concentric { curves } => {
            let places = [0, 1].map(|at| on_round_curve(sketch, curves[at], at == 1));
            RelationMark::on_each("Con", places, curves)
        }
        R::EqualRadius { curves } => {
            let places = curves.map(|curve| on_round_curve(sketch, curve, true));
            RelationMark::on_each("=", places, curves)
        }
        R::LineTangent { line, curve, .. } => {
            RelationMark::at("T", line_contact(sketch, *line, *curve), &[*line, *curve])
        }
        R::CircularTangent { curves, contact } => {
            RelationMark::at("T", circular_contact(sketch, *curves, *contact), curves)
        }
        _ => return smooth_or_symmetric_mark(sketch, relation),
    })
}

fn smooth_or_symmetric_mark(
    sketch: &Sketch2D,
    relation: &PlanarConstraint,
) -> Option<RelationMark> {
    match relation {
        PlanarConstraint::Smooth { curves } => Some(smooth_mark(sketch, *curves)),
        PlanarConstraint::Symmetric { elements, axis } => {
            Some(symmetric_mark(sketch, *elements, *axis))
        }
        _ => None,
    }
}

fn smooth_mark(sketch: &Sketch2D, curves: [SketchEntityId; 2]) -> RelationMark {
    let place = sketch
        .smooth_junction(curves)
        .and_then(|j| point_at(sketch, j.endpoints[0]));
    RelationMark::at("G2", place, &curves)
}

fn symmetric_mark(
    sketch: &Sketch2D,
    [a, b]: [SketchEntityId; 2],
    axis: SketchEntityId,
) -> RelationMark {
    let places = [
        on_entity(sketch, a),
        on_entity(sketch, b),
        on_line(sketch, axis, SYMMETRY_AXIS_PART),
    ];
    RelationMark::on_each("Sym", places, &[a, b, axis])
}

fn pair_middle(sketch: &Sketch2D, [a, b]: [SketchEntityId; 2]) -> Option<Point> {
    Some(between([point_at(sketch, a)?, point_at(sketch, b)?], 0.5))
}

fn line_contact(sketch: &Sketch2D, line: SketchEntityId, curve: SketchEntityId) -> Option<Point> {
    let ends = sketch.line(line).ok()?.endpoints;
    if let Ok(arc) = sketch.arc(curve)
        && let Some(point) = common_end(sketch, ends, [arc.start, arc.end])
    {
        return point_at(sketch, point);
    }
    ellipse_contact(sketch, line, curve)
        .or_else(|| circle_contact(sketch, line, curve))
        .or_else(|| on_line(sketch, line, 0.5))
}

/// The point of the circle that is nearest to the line.
fn circle_contact(sketch: &Sketch2D, line: SketchEntityId, curve: SketchEntityId) -> Option<Point> {
    let (center, radius) = circular(sketch, curve)?;
    let [x, y] = normal_to_line(sketch, line, center)?;
    Some([center[0] + radius * x, center[1] + radius * y])
}

/// The point of the ellipse where its tangent is parallel to the line, on the side of the line.
fn ellipse_contact(
    sketch: &Sketch2D,
    line: SketchEntityId,
    curve: SketchEntityId,
) -> Option<Point> {
    let ellipse = sketch.ellipse(curve).ok()?;
    let center = point_at(sketch, ellipse.center())?;
    let normal = normal_to_line(sketch, line, center)?;
    let ([x, y], [major, minor]) = (ellipse.major_axis(), ellipse.radii());
    let along = major * (normal[0] * x + normal[1] * y);
    let across = minor * (normal[1] * x - normal[0] * y);
    let [cos, sin] = toward([0.0; 2], [along, across])?;
    let (along, across) = (major * cos, minor * sin);
    Some([
        center[0] + along * x - across * y,
        center[1] + along * y + across * x,
    ])
}

/// The unit normal of the line that points from `from` to the line.
fn normal_to_line(sketch: &Sketch2D, line: SketchEntityId, from: Point) -> Option<Point> {
    let [a, b] = line_ends(sketch, line)?;
    let [x, y] = toward(a, b)?;
    let side = (a[0] - from[0]) * -y + (a[1] - from[1]) * x;
    Some(if side < 0.0 { [y, -x] } else { [-y, x] })
}

fn circular_contact(
    sketch: &Sketch2D,
    curves: [SketchEntityId; 2],
    contact: CircleContact,
) -> Option<Point> {
    if let (Ok(first), Ok(second)) = (sketch.arc(curves[0]), sketch.arc(curves[1]))
        && let ends = ([first.start, first.end], [second.start, second.end])
        && let Some(point) = common_end(sketch, ends.0, ends.1)
    {
        return point_at(sketch, point);
    }
    let (first, radius) = circular(sketch, curves[0])?;
    let (second, _) = circular(sketch, curves[1])?;
    let [x, y] = toward(first, second)?;
    let reach = match contact {
        CircleContact::SecondContainsFirst => -radius,
        CircleContact::External | CircleContact::FirstContainsSecond => radius,
    };
    Some([first[0] + reach * x, first[1] + reach * y])
}

/// The end that two curves share, as one point or as two points with a coincident relation.
fn common_end(
    sketch: &Sketch2D,
    first: [SketchEntityId; 2],
    second: [SketchEntityId; 2],
) -> Option<SketchEntityId> {
    if let Some(shared) = first.iter().find(|id| second.contains(id)) {
        return Some(*shared);
    }
    sketch.constraints().iter().find_map(|row| {
        let PlanarConstraint::Coincident { points: [a, b] } = row.relation else {
            return None;
        };
        let joined = |from, to| first.contains(&from) && second.contains(&to);
        joined(a, b).then_some(a).or(joined(b, a).then_some(b))
    })
}
