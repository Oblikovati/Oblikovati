// SPDX-License-Identifier: GPL-2.0-only
//! Pure conflict detection and preferred-point helpers for sketch geometric constraints.
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchAxisOperand, SketchEntityId,
};

pub(super) enum GeometricConflict {
    FixedOrReference,
    AlreadyExists,
    OverConstrained,
}

pub(super) fn preferred_geometric_relation(
    geometry: &Sketch2D,
    requests: &[AddConstraintArgs],
) -> Option<(PlanarConstraint, Vec<SketchEntityId>)> {
    let [request] = requests else {
        return None;
    };
    let refs = request.entities.as_deref()?;
    let [first, second] = *refs else {
        return None;
    };
    let (a, b) = (SketchEntityId(first), SketchEntityId(second));
    let kind = GeometricConstraintKind(request.kind.clone().into());
    if kind == GEO_CONSTRAINT_CONCENTRIC {
        let second_center = centered_curve_center(geometry, b)?;
        return Some((
            PlanarConstraint::Concentric { curves: [a, b] },
            vec![second_center],
        ));
    }
    if kind == GEO_CONSTRAINT_PARALLEL
        && geometry.line(a).is_ok()
        && let Ok(second_line) = geometry.line(b)
        && !entity_is_fixed(geometry, a)
    {
        return Some((
            PlanarConstraint::Lines {
                lines: [a, b],
                relation: LineRelation::Parallel,
            },
            second_line.endpoints.to_vec(),
        ));
    }
    if geometry.point(a).is_err() || geometry.point(b).is_err() {
        return None;
    }
    let relation = if kind == GEO_CONSTRAINT_HORIZONTAL || kind == GEO_CONSTRAINT_HORIZONTAL_ALIGN {
        PlanarConstraint::Horizontal { points: [a, b] }
    } else if kind == GEO_CONSTRAINT_VERTICAL || kind == GEO_CONSTRAINT_VERTICAL_ALIGN {
        PlanarConstraint::Vertical { points: [a, b] }
    } else {
        return None;
    };
    Some((relation, vec![b]))
}

pub(super) fn detect_geometric_conflict(
    geometry: &Sketch2D,
    requests: &[AddConstraintArgs],
) -> Option<GeometricConflict> {
    let [request] = requests else {
        return None;
    };
    let refs = request.entities.as_deref()?;
    let kind = GeometricConstraintKind(request.kind.clone().into());
    if kind == GEO_CONSTRAINT_HORIZONTAL || kind == GEO_CONSTRAINT_VERTICAL {
        let vertical = kind == GEO_CONSTRAINT_VERTICAL;
        if let [entity] = *refs {
            return detect_single_alignment_conflict(
                geometry,
                SketchEntityId(entity),
                request,
                vertical,
            );
        }
        if let [a, b] = *refs {
            let pair = [SketchEntityId(a), SketchEntityId(b)];
            if has_point_alignment(geometry, pair, vertical) {
                return Some(GeometricConflict::AlreadyExists);
            }
        }
    } else if kind == GEO_CONSTRAINT_PARALLEL
        && let [a, b] = *refs
    {
        let pair = [SketchEntityId(a), SketchEntityId(b)];
        if has_parallel_relation(geometry, pair) {
            return Some(GeometricConflict::AlreadyExists);
        }
        if entity_is_fixed(geometry, pair[0]) && entity_is_fixed(geometry, pair[1]) {
            return Some(GeometricConflict::FixedOrReference);
        }
    } else if (kind == GEO_CONSTRAINT_TANGENT
        || kind == GEO_CONSTRAINT_EQUAL_LENGTH
        || kind == GEO_CONSTRAINT_EQUAL_RADIUS)
        && let [a, b] = *refs
    {
        let pair = [SketchEntityId(a), SketchEntityId(b)];
        let dup = if kind == GEO_CONSTRAINT_TANGENT {
            has_tangent_relation(geometry, pair)
        } else {
            has_line_relation(geometry, pair, LineRelation::EqualLength)
                || geometry.constraints().iter().any(|c| {
                    matches!(c.relation, PlanarConstraint::EqualRadius { curves }
                        if curves == pair || curves == [pair[1], pair[0]])
                })
        };
        if dup {
            return Some(GeometricConflict::AlreadyExists);
        }
        if curve_is_fixed(geometry, pair[0]) && curve_is_fixed(geometry, pair[1]) {
            return Some(GeometricConflict::FixedOrReference);
        }
    } else if kind == GEO_CONSTRAINT_PERPENDICULAR {
        return detect_perpendicular_conflict(geometry, request, refs);
    } else if kind == GEO_CONSTRAINT_COLLINEAR
        && let [a, b] = *refs
    {
        return detect_collinear_conflict(
            geometry,
            [SketchEntityId(a), SketchEntityId(b)],
            request,
        );
    } else if kind == GEO_CONSTRAINT_CONCENTRIC
        && let [a, b] = *refs
    {
        let pair = [SketchEntityId(a), SketchEntityId(b)];
        if has_concentric(geometry, pair) {
            return Some(GeometricConflict::AlreadyExists);
        }
        if centers_have_driving_distance(geometry, pair) {
            return Some(GeometricConflict::OverConstrained);
        }
    }
    None
}

fn detect_collinear_conflict(
    geometry: &Sketch2D,
    pair: [SketchEntityId; 2],
    request: &AddConstraintArgs,
) -> Option<GeometricConflict> {
    if has_line_relation(geometry, pair, LineRelation::Collinear)
        || geometry.constraints().iter().any(|c| {
            matches!(c.relation, PlanarConstraint::AxisCollinear { axes } if {
                let ids = [axes[0].entity(), axes[1].entity()];
                ids == pair || ids == [pair[1], pair[0]]
            })
        })
    {
        return Some(GeometricConflict::AlreadyExists);
    }
    if curve_is_fixed(geometry, pair[0]) && curve_is_fixed(geometry, pair[1]) {
        return Some(GeometricConflict::FixedOrReference);
    }
    let major_one = request
        .use_ellipse_one_major_axis
        .as_deref()
        .copied()
        .unwrap_or(true);
    let major_two = request
        .use_ellipse_two_major_axis
        .as_deref()
        .copied()
        .unwrap_or(true);
    let (line_id, ellipse_id, major_axis) =
        if geometry.line(pair[0]).is_ok() && geometry.ellipse(pair[1]).is_ok() {
            (pair[0], pair[1], major_two)
        } else if geometry.ellipse(pair[0]).is_ok() && geometry.line(pair[1]).is_ok() {
            (pair[1], pair[0], major_one)
        } else {
            return None;
        };
    if !curve_is_fixed(geometry, line_id) {
        return None;
    }
    let line = geometry.line(line_id).ok()?;
    let (a, b) = (
        geometry.point(line.endpoints[0]).ok()?,
        geometry.point(line.endpoints[1]).ok()?,
    );
    let dx = (b.position[0] - a.position[0]).abs();
    let dy = (b.position[1] - a.position[1]).abs();
    if (has_ellipse_alignment(geometry, ellipse_id, major_axis, false) && dy > 1e-6 * dx.max(1.0))
        || (has_ellipse_alignment(geometry, ellipse_id, major_axis, true)
            && dx > 1e-6 * dy.max(1.0))
    {
        return Some(GeometricConflict::OverConstrained);
    }
    None
}

fn detect_perpendicular_conflict(
    geometry: &Sketch2D,
    request: &AddConstraintArgs,
    refs: &[u64],
) -> Option<GeometricConflict> {
    let [a, b] = *refs else {
        return None;
    };
    let pair = [SketchEntityId(a), SketchEntityId(b)];
    if geometry.line(pair[0]).is_ok() && geometry.line(pair[1]).is_ok() {
        if has_line_relation(geometry, pair, LineRelation::Perpendicular) {
            return Some(GeometricConflict::AlreadyExists);
        }
        if entity_is_fixed(geometry, pair[0]) && entity_is_fixed(geometry, pair[1]) {
            return Some(GeometricConflict::FixedOrReference);
        }
        if has_line_relation(geometry, pair, LineRelation::Parallel)
            || has_line_relation(geometry, pair, LineRelation::Collinear)
        {
            return Some(GeometricConflict::OverConstrained);
        }
        return None;
    }
    let first_major = request
        .use_ellipse_one_major_axis
        .as_deref()
        .copied()
        .unwrap_or(true);
    let second_major = request
        .use_ellipse_two_major_axis
        .as_deref()
        .copied()
        .unwrap_or(true);
    let axes = [
        axis_operand(geometry, pair[0], first_major)?,
        axis_operand(geometry, pair[1], second_major)?,
    ];
    if has_axis_relation(geometry, axes, true) {
        return Some(GeometricConflict::AlreadyExists);
    }
    if axis_is_fixed(geometry, axes[0]) && axis_is_fixed(geometry, axes[1]) {
        return Some(GeometricConflict::FixedOrReference);
    }
    if has_axis_relation(geometry, axes, false) || has_axis_collinear(geometry, axes) {
        return Some(GeometricConflict::OverConstrained);
    }
    None
}

fn axis_operand(
    geometry: &Sketch2D,
    id: SketchEntityId,
    major_axis: bool,
) -> Option<SketchAxisOperand> {
    if geometry.line(id).is_ok() {
        return Some(SketchAxisOperand::Line { line: id });
    }
    if geometry.ellipse(id).is_ok() {
        return Some(SketchAxisOperand::Ellipse {
            ellipse: id,
            major_axis,
        });
    }
    None
}

fn axis_is_fixed(geometry: &Sketch2D, operand: SketchAxisOperand) -> bool {
    match operand {
        SketchAxisOperand::Line { line } => entity_is_fixed(geometry, line),
        SketchAxisOperand::Ellipse { .. } => false,
    }
}

fn has_line_relation(
    geometry: &Sketch2D,
    pair: [SketchEntityId; 2],
    relation: LineRelation,
) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines { lines, relation: r }
                if r == relation && (lines == pair || lines == [pair[1], pair[0]])
        )
    })
}

fn has_axis_relation(
    geometry: &Sketch2D,
    pair: [SketchAxisOperand; 2],
    perpendicular: bool,
) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::AxisRelation { axes, perpendicular: p }
                if p == perpendicular && (axes == pair || axes == [pair[1], pair[0]])
        )
    })
}

fn has_axis_collinear(geometry: &Sketch2D, pair: [SketchAxisOperand; 2]) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::AxisCollinear { axes }
                if axes == pair || axes == [pair[1], pair[0]]
        )
    })
}

fn centered_curve_center(geometry: &Sketch2D, id: SketchEntityId) -> Option<SketchEntityId> {
    if let Ok(circle) = geometry.circle(id) {
        return Some(circle.center);
    }
    if let Ok(arc) = geometry.arc(id) {
        return Some(arc.center);
    }
    if let Ok(ellipse) = geometry.ellipse(id) {
        return Some(ellipse.center());
    }
    None
}

fn has_concentric(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::Concentric { curves } => curves == pair || curves == [pair[1], pair[0]],
        _ => false,
    })
}

fn centers_have_driving_distance(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    let (Some(a), Some(b)) = (
        centered_curve_center(geometry, pair[0]),
        centered_curve_center(geometry, pair[1]),
    ) else {
        return false;
    };
    if a == b {
        return false;
    }
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Distance { points, .. } if points == [a, b] || points == [b, a]
        ) && !geometry.dimension_is_reference(c.id).unwrap_or(false)
    })
}

fn has_tangent_relation(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::LineTangent { line, curve, .. } => {
            [line, curve] == pair || [curve, line] == pair
        }
        PlanarConstraint::CircularTangent { curves, .. } => {
            curves == pair || curves == [pair[1], pair[0]]
        }
        _ => false,
    })
}

fn curve_is_fixed(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    if let Ok(line) = geometry.line(id) {
        return line
            .endpoints
            .iter()
            .all(|pt| point_is_fixed(geometry, *pt));
    }
    if let Ok(circle) = geometry.circle(id) {
        let fixed_circle = geometry.constraints().iter().any(|c| {
            matches!(c.relation, PlanarConstraint::FixCircle { circle: c_id, .. } if c_id == id)
        });
        if fixed_circle {
            return true;
        }
        let driving_size = geometry.constraints().iter().any(|c| {
            !geometry.dimension_is_reference(c.id).unwrap_or(false)
                && matches!(
                    c.relation,
                    PlanarConstraint::Radius { curve, .. }
                        | PlanarConstraint::Diameter { curve, .. }
                    if curve == id
                )
        });
        return point_is_fixed(geometry, circle.center) && driving_size;
    }
    if let Ok(arc) = geometry.arc(id) {
        return point_is_fixed(geometry, arc.center)
            && point_is_fixed(geometry, arc.start)
            && point_is_fixed(geometry, arc.end);
    }
    false
}

fn detect_single_alignment_conflict(
    geometry: &Sketch2D,
    id: SketchEntityId,
    request: &AddConstraintArgs,
    vertical: bool,
) -> Option<GeometricConflict> {
    if let Ok(line) = geometry.line(id) {
        if has_line_alignment(geometry, id, vertical) {
            return Some(GeometricConflict::AlreadyExists);
        }
        if line
            .endpoints
            .iter()
            .all(|pt| point_is_fixed(geometry, *pt))
        {
            return Some(GeometricConflict::FixedOrReference);
        }
        if has_line_alignment(geometry, id, !vertical) {
            return Some(GeometricConflict::OverConstrained);
        }
    }
    if geometry.ellipse(id).is_ok() {
        let major_axis = request
            .use_ellipse_major_axis
            .as_deref()
            .copied()
            .unwrap_or(true);
        if has_ellipse_alignment(geometry, id, major_axis, vertical) {
            return Some(GeometricConflict::AlreadyExists);
        }
        if has_ellipse_alignment(geometry, id, major_axis, !vertical) {
            return Some(GeometricConflict::OverConstrained);
        }
    }
    None
}

fn entity_is_fixed(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    if let Ok(line) = geometry.line(id) {
        return line
            .endpoints
            .iter()
            .all(|pt| point_is_fixed(geometry, *pt));
    }
    point_is_fixed(geometry, id)
}

fn has_parallel_relation(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    let matches_pair = |a: SketchEntityId, b: SketchEntityId| [a, b] == pair || [b, a] == pair;
    geometry.constraints().iter().any(|c| match &c.relation {
        PlanarConstraint::Lines {
            lines,
            relation: LineRelation::Parallel,
        } => matches_pair(lines[0], lines[1]),
        PlanarConstraint::AxisRelation {
            axes,
            perpendicular: false,
        } => matches_pair(axes[0].entity(), axes[1].entity()),
        _ => false,
    })
}

fn point_is_fixed(geometry: &Sketch2D, point: SketchEntityId) -> bool {
    geometry.constraints().iter().any(|c| match &c.relation {
        PlanarConstraint::Fix { point: id, .. } => *id == point,
        PlanarConstraint::Ground { points } => points.iter().any(|p| p.id == point),
        _ => false,
    })
}

fn has_line_alignment(geometry: &Sketch2D, line: SketchEntityId, vertical: bool) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::LineHorizontal { line: id } => !vertical && id == line,
        PlanarConstraint::LineVertical { line: id } => vertical && id == line,
        _ => false,
    })
}

fn has_point_alignment(geometry: &Sketch2D, pair: [SketchEntityId; 2], vertical: bool) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::Horizontal { points } => {
            !vertical && (points == pair || points == [pair[1], pair[0]])
        }
        PlanarConstraint::Vertical { points } => {
            vertical && (points == pair || points == [pair[1], pair[0]])
        }
        _ => false,
    })
}

fn has_ellipse_alignment(
    geometry: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
    vertical: bool,
) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::EllipseAxisAlignment {
                ellipse: id,
                major_axis: m,
                vertical: v,
            } if id == ellipse && m == major_axis && v == vertical
        )
    })
}
