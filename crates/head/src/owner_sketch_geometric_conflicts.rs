// SPDX-License-Identifier: GPL-2.0-only
//! Pre-commit conflict detection for sketch geometric constraints.
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchAxisOperand, SketchEntityId,
};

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
        return detect_alignment_conflict(geometry, request, refs, kind == GEO_CONSTRAINT_VERTICAL);
    }
    if kind == GEO_CONSTRAINT_PERPENDICULAR {
        return detect_perpendicular_conflict(geometry, request, refs);
    }
    None
}

fn detect_alignment_conflict(
    geometry: &Sketch2D,
    request: &AddConstraintArgs,
    refs: &[u64],
    vertical: bool,
) -> Option<GeometricConflict> {
    if let [entity] = *refs {
        let id = SketchEntityId(entity);
        if geometry.line(id).is_ok() {
            if has_line_alignment(geometry, id, vertical) {
                return Some(GeometricConflict::AlreadyExists);
            }
            if line_is_fixed(geometry, id) {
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
        if line_is_fixed(geometry, pair[0]) && line_is_fixed(geometry, pair[1]) {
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
        SketchAxisOperand::Line { line } => line_is_fixed(geometry, line),
        SketchAxisOperand::Ellipse { .. } => false,
    }
}

fn line_is_fixed(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    geometry.line(id).is_ok_and(|line| {
        line.endpoints
            .iter()
            .all(|pt| point_is_fixed(geometry, *pt))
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
