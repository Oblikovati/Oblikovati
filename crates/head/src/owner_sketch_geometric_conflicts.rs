// SPDX-License-Identifier: GPL-2.0-only
//! Conflict detection for sketch geometric constraint authoring.
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};

pub(super) enum GeometricConflict {
    FixedOrReference,
    AlreadyExists,
    OverConstrained,
}

pub(super) fn detect_geometric_conflict(
    geometry: &Sketch2D,
    requests: &[AddConstraintArgs],
) -> Option<GeometricConflict> {
    if let Some(conflict) = detect_fix_conflict(geometry, requests) {
        return Some(conflict);
    }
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
        let pair = [SketchEntityId(a), SketchEntityId(b)];
        if has_tangent_relation(geometry, pair) {
            return Some(GeometricConflict::AlreadyExists);
        }
        if curve_is_fixed(geometry, pair[0]) && curve_is_fixed(geometry, pair[1]) {
            return Some(GeometricConflict::FixedOrReference);
        }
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

fn detect_fix_conflict(
    geometry: &Sketch2D,
    requests: &[AddConstraintArgs],
) -> Option<GeometricConflict> {
    if requests.is_empty()
        || !requests
            .iter()
            .all(|r| GeometricConstraintKind(r.kind.clone().into()) == GEO_CONSTRAINT_FIX)
    {
        return None;
    }
    if let [single] = requests
        && let Some([entity]) = single.entities.as_deref()
        && geometry.circle(SketchEntityId(*entity)).is_ok()
    {
        let id = SketchEntityId(*entity);
        if geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::FixCircle { circle, .. } if circle == id),
        ) {
            return Some(GeometricConflict::AlreadyExists);
        }
        return circle_has_driving_size(geometry, id).then_some(GeometricConflict::OverConstrained);
    }
    let all_fixed = requests.iter().all(|r| {
        matches!(r.entities.as_deref(), Some([pt]) if point_is_fixed(geometry, SketchEntityId(*pt)))
    });
    all_fixed.then_some(GeometricConflict::AlreadyExists)
}

fn circle_has_driving_size(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    geometry.constraints().iter().any(|c| {
        !geometry.dimension_is_reference(c.id).unwrap_or(false)
            && matches!(
                c.relation,
                PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. }
                if curve == id
            )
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
        let fixed_circle = geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::FixCircle { circle: c_id, .. } if c_id == id));
        return fixed_circle
            || (point_is_fixed(geometry, circle.center) && circle_has_driving_size(geometry, id));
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
