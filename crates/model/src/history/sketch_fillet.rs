// SPDX-License-Identifier: GPL-2.0-only
//! T-junction and arc-line 2D sketch fillet authoring over owned snapshot geometry.
use super::super::{DocumentSnapshot, RecipeReservations, sketch_primitive::append_primitive};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, Sketch2D, SketchCornerConstruction, SketchCornerSize, SketchEntityId,
        SketchError, SketchLineEnd, SketchPointInput, SketchPrimitiveCreation,
    },
};

/// Input for filleting a stem line whose endpoint meets the interior of a continuous through-line.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchTFilletCreation {
    pub through_line: SketchEntityId,
    pub stem_line: SketchEntityId,
    pub stem_end: SketchLineEnd,
    pub side_point: [f64; 2],
    pub radius: f64,
    pub construction: bool,
}

/// Input for filleting an arc and a line that meet at a shared or coincident endpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchArcLineFilletCreation {
    pub arc: SketchEntityId,
    pub arc_end: SketchLineEnd,
    pub line: SketchEntityId,
    pub line_end: SketchLineEnd,
    pub radius: f64,
    pub construction: bool,
}

/// Created fillet arc identity for T-junction or arc-line fillets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchFilletBlendReport {
    pub entity: SketchEntityId,
    pub trimmed_points: [SketchEntityId; 2],
}

impl DocumentSnapshot {
    /// Add an `EqualRadius` constraint between two circular sketch curves, owned by `owner`.
    pub fn add_sketch_equal_radius(
        &mut self,
        sketch: DocumentSketchId,
        owner: SketchEntityId,
        curves: [SketchEntityId; 2],
        ids: &mut RecipeReservations<'_>,
    ) -> Result<crate::sketch::SketchConstraintId, SketchError> {
        let mut geometry = self.sketches.get(sketch)?.geometry().clone();
        let id = ids
            .allocate_sketch_constraint(sketch)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_constraint(id, PlanarConstraint::EqualRadius { curves })?;
        geometry.own_relation(owner, id)?;
        self.sketches.replace_geometry(sketch, geometry)?;
        Ok(id)
    }

    /// Apply a T-junction fillet between a continuous through-line and an incident stem line.
    pub fn create_sketch_t_fillet(
        &mut self,
        sketch: DocumentSketchId,
        input: &SketchTFilletCreation,
        constructor: &dyn SketchCornerConstruction,
        residual_bound: f64,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchFilletBlendReport, SketchError> {
        let mut geometry = self.sketches.get(sketch)?.geometry().clone();
        let corner_pts = t_junction_corner_points(&geometry, input)?;
        let seed = constructor
            .construct_corner(
                corner_pts,
                SketchCornerSize::Fillet(input.radius),
                residual_bound,
            )
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        let Some((center, counter_clockwise)) = seed.arc else {
            return Err(SketchError::Definition(
                "t-junction fillet: expected an arc seed".into(),
            ));
        };
        let stem_report = geometry
            .replace_line_endpoint(
                input.stem_line,
                input.stem_end,
                seed.endpoints[1],
                &mut || ids.allocate_sketch_entity(),
            )
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        let through_pt = ids
            .allocate_sketch_entity()
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_defining_point(through_pt, seed.endpoints[0])?;
        let primitive = SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(center),
            endpoints: [
                SketchPointInput::Owned(through_pt),
                SketchPointInput::Owned(stem_report.created),
            ],
            counter_clockwise,
            construction: input.construction,
        };
        let report = append_primitive(&mut geometry, sketch, &primitive, ids)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        add_point_on_line(&mut geometry, sketch, through_pt, input.through_line, ids)?;
        add_point_on_line(
            &mut geometry,
            sketch,
            stem_report.previous,
            input.stem_line,
            ids,
        )?;
        for line in [input.through_line, input.stem_line] {
            let tid = ids
                .allocate_sketch_constraint(sketch)
                .map_err(|e| SketchError::Definition(e.to_string()))?;
            geometry.add_line_tangent(tid, line, report.entity)?;
        }
        self.sketches.replace_geometry(sketch, geometry)?;
        Ok(SketchFilletBlendReport {
            entity: report.entity,
            trimmed_points: [through_pt, stem_report.created],
        })
    }

    /// Apply an arc-line fillet at a shared or coincident junction, trimming both source curves.
    pub fn create_sketch_arc_line_fillet(
        &mut self,
        sketch: DocumentSketchId,
        input: &SketchArcLineFilletCreation,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchFilletBlendReport, SketchError> {
        let mut geometry = self.sketches.get(sketch)?.geometry().clone();
        let solved = solve_arc_line_fillet(&geometry, input)?;
        let arc_report = geometry
            .replace_arc_endpoint(input.arc, input.arc_end, solved.arc_tangent, &mut || {
                ids.allocate_sketch_entity()
            })
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        let line_report = geometry
            .replace_line_endpoint(input.line, input.line_end, solved.line_tangent, &mut || {
                ids.allocate_sketch_entity()
            })
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        let primitive = SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(solved.center),
            endpoints: [
                SketchPointInput::Owned(arc_report.created),
                SketchPointInput::Owned(line_report.created),
            ],
            counter_clockwise: solved.counter_clockwise,
            construction: input.construction,
        };
        let report = append_primitive(&mut geometry, sketch, &primitive, ids)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        let arc_tan_id = ids
            .allocate_sketch_constraint(sketch)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_circular_tangent(arc_tan_id, [input.arc, report.entity])?;
        let line_tan_id = ids
            .allocate_sketch_constraint(sketch)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        geometry.add_line_tangent(line_tan_id, input.line, report.entity)?;
        self.sketches.replace_geometry(sketch, geometry)?;
        Ok(SketchFilletBlendReport {
            entity: report.entity,
            trimmed_points: [arc_report.created, line_report.created],
        })
    }
}

fn add_point_on_line(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    point: SketchEntityId,
    line: SketchEntityId,
    ids: &mut RecipeReservations<'_>,
) -> Result<(), SketchError> {
    let id = ids
        .allocate_sketch_constraint(sketch)
        .map_err(|e| SketchError::Definition(e.to_string()))?;
    geometry.add_constraint(id, PlanarConstraint::PointOnLine { point, line })
}

fn t_junction_corner_points(
    geometry: &Sketch2D,
    input: &SketchTFilletCreation,
) -> Result<[[f64; 2]; 3], SketchError> {
    let through = geometry.line(input.through_line)?;
    let stem = geometry.line(input.stem_line)?;
    let (j_idx, far_idx) = if input.stem_end == SketchLineEnd::First {
        (0, 1)
    } else {
        (1, 0)
    };
    let junction = geometry.point(stem.endpoints[j_idx])?.position;
    let stem_far = geometry.point(stem.endpoints[far_idx])?.position;
    let t0 = geometry.point(through.endpoints[0])?.position;
    let t1 = geometry.point(through.endpoints[1])?.position;
    let dir = [t1[0] - t0[0], t1[1] - t0[1]];
    let side_dot =
        (input.side_point[0] - junction[0]) * dir[0] + (input.side_point[1] - junction[1]) * dir[1];
    let through_far = if side_dot >= 0.0 { t1 } else { t0 };
    Ok([junction, through_far, stem_far])
}

struct ArcLineFilletSeed {
    center: [f64; 2],
    arc_tangent: [f64; 2],
    line_tangent: [f64; 2],
    counter_clockwise: bool,
}

fn solve_arc_line_fillet(
    geometry: &Sketch2D,
    input: &SketchArcLineFilletCreation,
) -> Result<ArcLineFilletSeed, SketchError> {
    if !input.radius.is_finite() || input.radius <= 0.0 {
        return Err(SketchError::Definition(
            "arc-line fillet radius: expected finite positive value".into(),
        ));
    }
    let arc = geometry.arc(input.arc)?;
    let line = geometry.line(input.line)?;
    let (arc_j_id, arc_far_id) = match input.arc_end {
        SketchLineEnd::First => (arc.start, arc.end),
        SketchLineEnd::Last => (arc.end, arc.start),
    };
    let (line_j_id, line_far_id) = match input.line_end {
        SketchLineEnd::First => (line.endpoints[0], line.endpoints[1]),
        SketchLineEnd::Last => (line.endpoints[1], line.endpoints[0]),
    };
    if !geometry.points_coincident(arc_j_id, line_j_id)? {
        return Err(SketchError::Definition(
            "arc-line fillet: expected arc and line to meet at a coincident endpoint".into(),
        ));
    }
    let ca = geometry.point(arc.center)?.position;
    let j = geometry.point(arc_j_id)?.position;
    let line_far = geometry.point(line_far_id)?.position;
    let _arc_far = geometry.point(arc_far_id)?.position;
    let ra = (j[0] - ca[0]).hypot(j[1] - ca[1]);
    let line_vec = [line_far[0] - j[0], line_far[1] - j[1]];
    let line_len = line_vec[0].hypot(line_vec[1]);
    if ra <= 1e-9 || line_len <= 1e-9 {
        return Err(SketchError::Definition(
            "arc-line fillet: degenerate arc or line".into(),
        ));
    }
    let u = [line_vec[0] / line_len, line_vec[1] / line_len];
    let rj = [(j[0] - ca[0]) / ra, (j[1] - ca[1]) / ra];
    let into_arc_ccw = match input.arc_end {
        SketchLineEnd::First => arc.counter_clockwise,
        SketchLineEnd::Last => !arc.counter_clockwise,
    };
    let ta = if into_arc_ccw {
        [-rj[1], rj[0]]
    } else {
        [rj[1], -rj[0]]
    };
    let mut n = [-u[1], u[0]];
    if n[0] * ta[0] + n[1] * ta[1] < 0.0 {
        n = [-n[0], -n[1]];
    }
    let r = input.radius;
    let p0 = [j[0] + r * n[0] - ca[0], j[1] + r * n[1] - ca[1]];
    let a_start = (geometry.point(arc.start)?.position[1] - ca[1])
        .atan2(geometry.point(arc.start)?.position[0] - ca[0]);
    let a_end = (geometry.point(arc.end)?.position[1] - ca[1])
        .atan2(geometry.point(arc.end)?.position[0] - ca[0]);
    let mut best: Option<(f64, ArcLineFilletSeed)> = None;
    let mut target_radii = vec![ra + r];
    if ra > r + 1e-9 {
        target_radii.push(ra - r);
    }
    for d in target_radii {
        let b = 2.0 * (p0[0] * u[0] + p0[1] * u[1]);
        let c = p0[0] * p0[0] + p0[1] * p0[1] - d * d;
        let disc = b * b - 4.0 * c;
        if disc < 0.0 {
            continue;
        }
        let sqrt_disc = disc.sqrt();
        for s in [0.5 * (-b - sqrt_disc), 0.5 * (-b + sqrt_disc)] {
            if s <= 1e-7 || s >= line_len - 1e-7 {
                continue;
            }
            let center = [j[0] + s * u[0] + r * n[0], j[1] + s * u[1] + r * n[1]];
            let dc = [center[0] - ca[0], center[1] - ca[1]];
            let dist = dc[0].hypot(dc[1]);
            if dist <= 1e-9 {
                continue;
            }
            let arc_tangent = [ca[0] + ra * dc[0] / dist, ca[1] + ra * dc[1] / dist];
            let ang = (arc_tangent[1] - ca[1]).atan2(arc_tangent[0] - ca[0]);
            if !angle_strictly_on_arc(ang, a_start, a_end, arc.counter_clockwise) {
                continue;
            }
            let line_tangent = [j[0] + s * u[0], j[1] + s * u[1]];
            let fa = (arc_tangent[1] - center[1]).atan2(arc_tangent[0] - center[0]);
            let fl = (line_tangent[1] - center[1]).atan2(line_tangent[0] - center[0]);
            let delta = (fl - fa).rem_euclid(std::f64::consts::TAU);
            let counter_clockwise = delta < std::f64::consts::PI;
            let candidate = ArcLineFilletSeed {
                center,
                arc_tangent,
                line_tangent,
                counter_clockwise,
            };
            if best.as_ref().is_none_or(|(best_s, _)| s < *best_s) {
                best = Some((s, candidate));
            }
        }
    }
    best.map(|(_, seed)| seed).ok_or_else(|| {
        SketchError::Definition("arc-line fillet: radius does not fit between arc and line".into())
    })
}

fn angle_strictly_on_arc(angle: f64, start: f64, end: f64, ccw: bool) -> bool {
    let tau = std::f64::consts::TAU;
    let eps = 1e-6;
    if ccw {
        let span = (end - start).rem_euclid(tau);
        let offset = (angle - start).rem_euclid(tau);
        offset > eps && offset < span - eps
    } else {
        let span = (start - end).rem_euclid(tau);
        let offset = (start - angle).rem_euclid(tau);
        offset > eps && offset < span - eps
    }
}
