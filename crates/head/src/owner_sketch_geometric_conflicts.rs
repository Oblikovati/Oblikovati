// SPDX-License-Identifier: GPL-2.0-only
//! Pre-solve conflict detection for interactive sketch geometric constraints.
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};

pub(super) enum GeometricConflict {
    FixedOrReference,
    AlreadyExists,
    OverConstrained,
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
        return detect_alignment_conflict(geometry, refs, request, kind == GEO_CONSTRAINT_VERTICAL);
    }
    if kind == GEO_CONSTRAINT_TANGENT
        && let [a, b] = *refs
    {
        return detect_tangent_conflict(geometry, [SketchEntityId(a), SketchEntityId(b)]);
    }
    if kind == GEO_CONSTRAINT_COLLINEAR
        && let [a, b] = *refs
    {
        return detect_collinear_conflict(
            geometry,
            [SketchEntityId(a), SketchEntityId(b)],
            request,
        );
    }
    None
}

fn detect_alignment_conflict(
    geometry: &Sketch2D,
    refs: &[u64],
    request: &AddConstraintArgs,
    vertical: bool,
) -> Option<GeometricConflict> {
    if let [entity] = *refs {
        let id = SketchEntityId(entity);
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
    } else if let [a, b] = *refs {
        let pair = [SketchEntityId(a), SketchEntityId(b)];
        if has_point_alignment(geometry, pair, vertical) {
            return Some(GeometricConflict::AlreadyExists);
        }
    }
    None
}

fn detect_tangent_conflict(
    geometry: &Sketch2D,
    pair: [SketchEntityId; 2],
) -> Option<GeometricConflict> {
    if has_tangent_relation(geometry, pair) {
        return Some(GeometricConflict::AlreadyExists);
    }
    if curve_is_fixed(geometry, pair[0]) && curve_is_fixed(geometry, pair[1]) {
        return Some(GeometricConflict::FixedOrReference);
    }
    None
}

fn detect_collinear_conflict(
    geometry: &Sketch2D,
    pair: [SketchEntityId; 2],
    request: &AddConstraintArgs,
) -> Option<GeometricConflict> {
    if has_collinear_relation(geometry, pair) {
        return Some(GeometricConflict::AlreadyExists);
    }
    if curve_is_fixed(geometry, pair[0]) && curve_is_fixed(geometry, pair[1]) {
        return Some(GeometricConflict::FixedOrReference);
    }
    if collinear_ellipse_axis_conflict(geometry, pair, request) {
        return Some(GeometricConflict::OverConstrained);
    }
    None
}

fn has_collinear_relation(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::Lines {
            lines,
            relation: LineRelation::Collinear,
        } => lines == pair || lines == [pair[1], pair[0]],
        PlanarConstraint::AxisCollinear { axes } => {
            let ids = axes.map(|axis| axis.entity());
            ids == pair || ids == [pair[1], pair[0]]
        }
        _ => false,
    })
}

fn collinear_ellipse_axis_conflict(
    geometry: &Sketch2D,
    pair: [SketchEntityId; 2],
    request: &AddConstraintArgs,
) -> bool {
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
            return false;
        };
    if !curve_is_fixed(geometry, line_id) {
        return false;
    }
    let Ok(line) = geometry.line(line_id) else {
        return false;
    };
    let (Ok(a), Ok(b)) = (
        geometry.point(line.endpoints[0]),
        geometry.point(line.endpoints[1]),
    ) else {
        return false;
    };
    let dx = (b.position[0] - a.position[0]).abs();
    let dy = (b.position[1] - a.position[1]).abs();
    let horizontal_conflict =
        has_ellipse_alignment(geometry, ellipse_id, major_axis, false) && dy > 1e-6 * dx.max(1.0);
    let vertical_conflict =
        has_ellipse_alignment(geometry, ellipse_id, major_axis, true) && dx > 1e-6 * dy.max(1.0);
    horizontal_conflict || vertical_conflict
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
        let fixed_circle = geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::FixCircle { circle: c_id, .. } if c_id == id),
        );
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
