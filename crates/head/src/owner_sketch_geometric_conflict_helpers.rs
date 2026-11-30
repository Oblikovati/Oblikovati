// SPDX-License-Identifier: GPL-2.0-only
//! Fix conflict detection and preferred-point helpers for sketch geometric constraints.
use super::{GeometricConflict, centered_curve_center, entity_is_fixed, point_is_fixed};
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};

pub(in super::super) fn preferred_geometric_relation(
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

pub(super) fn detect_fix_conflict(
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

pub(super) fn circle_has_driving_size(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    geometry.constraints().iter().any(|c| {
        !geometry.dimension_is_reference(c.id).unwrap_or(false)
            && matches!(
                c.relation,
                PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. }
                if curve == id
            )
    })
}
