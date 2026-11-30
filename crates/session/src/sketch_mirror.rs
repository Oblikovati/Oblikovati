// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Mirror command execution, Self Symmetric crossing-spline reflection, and associative constraints.
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{DocumentSnapshot, RecipeReservations},
    sketch::{
        PlanarConstraint, Sketch2D, SketchCopyError, SketchCopyOperation, SketchEntityId,
        SketchError, SketchSpline2D, SketchSplineKind,
    },
};

const AXIS_EPS: f64 = 1e-6;

/// Entities created or modified by committing one 2D Sketch Mirror operation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SketchMirrorOutcome {
    pub created_entities: Vec<SketchEntityId>,
    pub modified_splines: Vec<SketchEntityId>,
}

/// Returns true when the mirror selection is eligible for the Self Symmetric option:
/// a valid straight mirror line and at least one open interpolation spline that crosses it.
pub fn is_self_symmetric_eligible(
    sketch: &Sketch2D,
    entities: &[SketchEntityId],
    mirror_line: SketchEntityId,
) -> bool {
    let Some((start, unit)) = mirror_line_frame(sketch, mirror_line) else {
        return false;
    };
    entities
        .iter()
        .any(|id| spline_crosses_axis(sketch, *id, start, unit))
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Mirror selected 2D sketch entities across `mirror_line` in one atomic undoable transaction.
    /// When `self_symmetric` is enabled, eligible crossing interpolation splines are reflected
    /// in-place into symmetric arches about `mirror_line`.
    pub fn mirror_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        mirror_line: SketchEntityId,
        self_symmetric: bool,
    ) -> Result<SketchMirrorOutcome, CommandError<SketchError>> {
        let to_copy: Vec<SketchEntityId> = entities
            .iter()
            .copied()
            .filter(|id| *id != mirror_line)
            .collect();
        if !self_symmetric && to_copy.is_empty() {
            // Self-reference (e.g. mirroring a segment across itself): clean no-op with no error.
            return Ok(SketchMirrorOutcome::default());
        }
        let label = if self_symmetric {
            "Mirror sketch entities (Self Symmetric)"
        } else {
            "Mirror sketch entities"
        };
        self.run(label, |snapshot, reservations| {
            apply_sketch_mirror(
                snapshot,
                sketch,
                entities,
                mirror_line,
                self_symmetric,
                reservations,
            )
        })
    }
}

fn apply_sketch_mirror(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
    mirror_line: SketchEntityId,
    self_symmetric: bool,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchMirrorOutcome, SketchError> {
    let mut geometry = snapshot.sketches.get(sketch)?.geometry().clone();
    let Some((start, unit)) = mirror_line_frame(&geometry, mirror_line) else {
        return Err(SketchError::Definition(format!(
            "mirror line {mirror_line:?}: expected a non-degenerate straight line"
        )));
    };

    let mut outcome = SketchMirrorOutcome::default();
    let mut copy_targets = Vec::new();

    for &id in entities {
        if id == mirror_line {
            continue;
        }
        if self_symmetric && spline_crosses_axis(&geometry, id, start, unit) {
            apply_self_symmetric_spline(&mut geometry, id, start, unit, ids)?;
            outcome.modified_splines.push(id);
        } else {
            copy_targets.push(id);
        }
    }

    if !copy_targets.is_empty() {
        let mut reserve = || ids.allocate_sketch_entity();
        let report = geometry
            .copy_selected_entities(
                &copy_targets,
                SketchCopyOperation::Mirror(mirror_line),
                &mut reserve,
            )
            .map_err(copy_error_to_sketch)?;
        let pairs: Vec<(SketchEntityId, SketchEntityId)> = copy_targets
            .iter()
            .copied()
            .zip(report.copies.iter().copied())
            .collect();
        attach_associative_constraints(&mut geometry, sketch, &pairs, mirror_line, snapshot, ids);
        outcome.created_entities = report.copies;
    }

    let _ = geometry.solve(&snapshot.parameters, Default::default(), || false);
    snapshot.sketches.replace_geometry(sketch, geometry)?;
    Ok(outcome)
}

fn copy_error_to_sketch(error: SketchCopyError) -> SketchError {
    match error {
        SketchCopyError::Sketch(err) => err,
        SketchCopyError::Identity(err) => SketchError::Definition(err.to_string()),
    }
}

fn mirror_line_frame(
    sketch: &Sketch2D,
    mirror_line: SketchEntityId,
) -> Option<([f64; 2], [f64; 2])> {
    let line = sketch.line(mirror_line).ok()?;
    let start = sketch.point(line.endpoints[0]).ok()?.position;
    let end = sketch.point(line.endpoints[1]).ok()?.position;
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= AXIS_EPS {
        return None;
    }
    Some((start, [dx / len, dy / len]))
}

fn signed_distance(point: [f64; 2], start: [f64; 2], unit: [f64; 2]) -> f64 {
    unit[0] * (point[1] - start[1]) - unit[1] * (point[0] - start[0])
}

fn reflect_point(point: [f64; 2], start: [f64; 2], unit: [f64; 2]) -> [f64; 2] {
    let t = (point[0] - start[0]) * unit[0] + (point[1] - start[1]) * unit[1];
    let foot = [start[0] + t * unit[0], start[1] + t * unit[1]];
    [2.0 * foot[0] - point[0], 2.0 * foot[1] - point[1]]
}

fn spline_crosses_axis(
    sketch: &Sketch2D,
    id: SketchEntityId,
    start: [f64; 2],
    unit: [f64; 2],
) -> bool {
    let Ok(spline) = sketch.spline(id) else {
        return false;
    };
    if spline.closed() || !matches!(spline.kind(), SketchSplineKind::Fit { .. }) {
        return false;
    }
    let mut has_pos = false;
    let mut has_neg = false;
    for &pt_id in spline.points() {
        let Ok(pt) = sketch.point(pt_id) else {
            continue;
        };
        let d = signed_distance(pt.position, start, unit);
        if d > AXIS_EPS {
            has_pos = true;
        } else if d < -AXIS_EPS {
            has_neg = true;
        }
    }
    has_pos && has_neg
}

fn apply_self_symmetric_spline(
    geometry: &mut Sketch2D,
    spline_id: SketchEntityId,
    start: [f64; 2],
    unit: [f64; 2],
    ids: &mut RecipeReservations<'_>,
) -> Result<(), SketchError> {
    let spline = geometry.spline(spline_id)?.clone();
    let orig_ids = spline.points().to_vec();
    let orig_positions: Vec<[f64; 2]> = orig_ids
        .iter()
        .map(|id| geometry.point(*id).map(|p| p.position))
        .collect::<Result<_, _>>()?;
    let new_positions = build_self_symmetric_points(&orig_positions, start, unit);
    if new_positions.len() == orig_ids.len() {
        for (pt_id, pos) in orig_ids.iter().copied().zip(new_positions.iter().copied()) {
            geometry.set_position(pt_id, pos)?;
        }
        return Ok(());
    }
    let mut new_point_ids = Vec::with_capacity(new_positions.len());
    for pos in new_positions {
        let pt_id = ids
            .allocate_sketch_entity()
            .map_err(|err| SketchError::Definition(err.to_string()))?;
        geometry.add_defining_point(pt_id, pos)?;
        new_point_ids.push(pt_id);
    }
    let replacement = SketchSpline2D::new(spline_id, new_point_ids, false, spline.kind())?;
    *geometry.spline_mut(spline_id)? = replacement;
    Ok(())
}

fn build_self_symmetric_points(
    positions: &[[f64; 2]],
    start: [f64; 2],
    unit: [f64; 2],
) -> Vec<[f64; 2]> {
    let dists: Vec<f64> = positions
        .iter()
        .map(|p| signed_distance(*p, start, unit))
        .collect();
    let first_sign = dists
        .iter()
        .copied()
        .find(|d| d.abs() > AXIS_EPS)
        .map(f64::signum)
        .unwrap_or(1.0);

    let mut prefix = Vec::new();
    let mut axis_pt = None;
    for idx in 0..positions.len() {
        let d = dists[idx];
        if d.abs() <= AXIS_EPS {
            axis_pt = Some(positions[idx]);
            break;
        }
        if d.signum() == first_sign {
            prefix.push(positions[idx]);
            if let Some(&next_d) = dists.get(idx + 1)
                && next_d.abs() > AXIS_EPS
                && next_d.signum() != first_sign
            {
                let alpha = d.abs() / (d.abs() + next_d.abs());
                let a = positions[idx];
                let b = positions[idx + 1];
                axis_pt = Some([a[0] + alpha * (b[0] - a[0]), a[1] + alpha * (b[1] - a[1])]);
                break;
            }
        } else {
            break;
        }
    }

    let mut result = prefix.clone();
    if let Some(mid) = axis_pt {
        result.push(mid);
    }
    for pt in prefix.iter().rev() {
        result.push(reflect_point(*pt, start, unit));
    }
    result
}

fn attach_associative_constraints(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    pairs: &[(SketchEntityId, SketchEntityId)],
    mirror_line: SketchEntityId,
    snapshot: &DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
) {
    for &(src, dst) in pairs {
        let circle_centers = match (geometry.circle(src), geometry.circle(dst)) {
            (Ok(sc), Ok(dc)) => Some([sc.center, dc.center]),
            _ => None,
        };
        if let Some(centers) = circle_centers {
            try_add_constraint(
                geometry,
                sketch,
                snapshot,
                ids,
                PlanarConstraint::EqualRadius { curves: [src, dst] },
            );
            try_add_constraint(
                geometry,
                sketch,
                snapshot,
                ids,
                PlanarConstraint::Symmetric {
                    elements: centers,
                    axis: mirror_line,
                },
            );
            continue;
        }
        let line_endpoints = match (geometry.line(src), geometry.line(dst)) {
            (Ok(sl), Ok(dl)) => Some((sl.endpoints, dl.endpoints)),
            _ => None,
        };
        if let Some((se, de)) = line_endpoints {
            for idx in 0..2 {
                try_add_constraint(
                    geometry,
                    sketch,
                    snapshot,
                    ids,
                    PlanarConstraint::Symmetric {
                        elements: [se[idx], de[idx]],
                        axis: mirror_line,
                    },
                );
            }
        }
    }
}

fn try_add_constraint(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    snapshot: &DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    constraint: PlanarConstraint,
) {
    let mut candidate = geometry.clone();
    let Ok(id) = ids.allocate_sketch_constraint(sketch) else {
        return;
    };
    if candidate.add_constraint(id, constraint).is_err() {
        return;
    }
    if candidate
        .solve(&snapshot.parameters, Default::default(), || false)
        .is_ok()
    {
        *geometry = candidate;
    }
}
