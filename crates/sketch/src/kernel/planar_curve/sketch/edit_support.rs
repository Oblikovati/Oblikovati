// SPDX-License-Identifier: GPL-2.0-only
//! Shared geometry and intersection helpers for 2D sketch extend, split, and trim planning.

use super::{
    ResolvedSketchCurve, SketchCurveFailure, SketchIntersectionOptionsV1, SketchLineDomain, shape,
};
use crate::kernel::planar_curve::{
    PlanarCurveDefinition, PlanarIntersectionOptions, intersect_planar_curves,
};
use crate::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchEntityId, SketchLine2D, SketchReadIndex,
};
use std::f64::consts::TAU;

pub(super) const PARAM_TOLERANCE: f64 = 1e-6;
pub(super) const ANGLE_TOLERANCE: f64 = 1e-6;

pub(super) fn default_edit_options() -> SketchIntersectionOptionsV1 {
    SketchIntersectionOptionsV1 {
        intersection: PlanarIntersectionOptions {
            confusion_tolerance: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
            intersection_tolerance: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
            maximum_point_residual: 1e-4,
        },
        maximum_endpoint_residual: 1e-4,
    }
}

pub(super) fn segment_targets(
    sketch: &SketchReadIndex<'_>,
    source: SketchEntityId,
    limit: f64,
) -> Result<Vec<ResolvedSketchCurve>, SketchCurveFailure> {
    let mut targets = Vec::new();
    for &entity in sketch.entity_ids() {
        if is_curve_target(sketch, source, entity) {
            targets.push(shape::resolve(
                sketch,
                entity,
                SketchLineDomain::Segment,
                limit,
            )?);
        }
    }
    targets.sort_by_key(|target| target.entity);
    Ok(targets)
}

fn is_curve_target(
    sketch: &SketchReadIndex<'_>,
    source: SketchEntityId,
    entity: SketchEntityId,
) -> bool {
    entity != source
        && !matches!(
            sketch.entity(entity),
            Ok(OwnedSketchGeometry::Point(_) | OwnedSketchGeometry::Text(_))
        )
}

pub(super) fn intersect_against_targets(
    source_definition: &PlanarCurveDefinition,
    targets: &[ResolvedSketchCurve],
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let mut hits = Vec::new();
    for target in targets {
        let report =
            intersect_planar_curves(source_definition, &target.definition, options.intersection)
                .map_err(|cause| SketchCurveFailure::curve(target.entity, cause))?;
        append_report_hits(report, &mut hits);
    }
    Ok(hits)
}

fn append_report_hits(
    report: crate::kernel::planar_curve::PlanarIntersectionReport,
    hits: &mut Vec<[f64; 2]>,
) {
    hits.extend(report.points.into_iter().map(|p| p.position));
    for overlap in report.overlaps {
        hits.extend(overlap.first.map(|p| p.position));
        hits.extend(overlap.last.map(|p| p.position));
    }
}

pub(super) fn collect_intersection_points(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let index = sketch.read_index();
    let source = shape::resolve(
        &index,
        entity,
        SketchLineDomain::Segment,
        options.maximum_endpoint_residual,
    )?;
    let targets = segment_targets(&index, entity, options.maximum_endpoint_residual)?;
    intersect_against_targets(&source.definition, &targets, options)
}

pub(super) struct LineFrame {
    pub(super) start: [f64; 2],
    pub(super) dir: [f64; 2],
    pub(super) length: f64,
}

impl LineFrame {
    pub(super) fn resolve(
        sketch: &Sketch2D,
        line: SketchLine2D,
    ) -> Result<Option<Self>, SketchCurveFailure> {
        let start = sketch_point_pos(sketch, line.id, line.endpoints[0])?;
        let end = sketch_point_pos(sketch, line.id, line.endpoints[1])?;
        let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
        let length = dx.hypot(dy);
        if length <= PARAM_TOLERANCE {
            return Ok(None);
        }
        Ok(Some(Self {
            start,
            dir: [dx / length, dy / length],
            length,
        }))
    }

    pub(super) fn project(&self, point: [f64; 2]) -> f64 {
        (point[0] - self.start[0]) * self.dir[0] + (point[1] - self.start[1]) * self.dir[1]
    }

    pub(super) fn perp(&self, point: [f64; 2]) -> f64 {
        ((point[0] - self.start[0]) * self.dir[1] - (point[1] - self.start[1]) * self.dir[0]).abs()
    }

    pub(super) fn point_at(&self, t: f64) -> [f64; 2] {
        [
            self.start[0] + self.dir[0] * t,
            self.start[1] + self.dir[1] * t,
        ]
    }

    pub(super) fn interior_splits(
        &self,
        sketch: &Sketch2D,
        line_id: SketchEntityId,
        options: SketchIntersectionOptionsV1,
    ) -> Result<Vec<f64>, SketchCurveFailure> {
        let mut splits = Vec::new();
        for hit in collect_intersection_points(sketch, line_id, options)? {
            let t = self.project(hit);
            if t > PARAM_TOLERANCE && t < self.length - PARAM_TOLERANCE {
                splits.push(t);
            }
        }
        dedup_sorted(&mut splits, PARAM_TOLERANCE);
        Ok(splits)
    }
}

pub(super) fn circle_hit_angles(
    sketch: &Sketch2D,
    circle: crate::sketch::SketchCircle2D,
    options: SketchIntersectionOptionsV1,
) -> Result<([f64; 2], Vec<f64>), SketchCurveFailure> {
    let center = sketch
        .point(circle.center)
        .map_err(|cause| SketchCurveFailure::model(circle.id, cause))?
        .position;
    let mut angles = Vec::new();
    for hit in collect_intersection_points(sketch, circle.id, options)? {
        angles.push(normalized_angle(center, hit));
    }
    Ok((center, angles))
}

pub(super) struct ArcFrame {
    pub(super) center: [f64; 2],
    pub(super) radius: f64,
    pub(super) start_angle: f64,
    pub(super) end_angle: f64,
    pub(super) span: f64,
    pub(super) counter_clockwise: bool,
}

impl ArcFrame {
    pub(super) fn resolve(
        sketch: &Sketch2D,
        arc: SketchArc2D,
    ) -> Result<Option<Self>, SketchCurveFailure> {
        let center = sketch_point_pos(sketch, arc.id, arc.center)?;
        let start_pos = sketch_point_pos(sketch, arc.id, arc.start)?;
        let end_pos = sketch_point_pos(sketch, arc.id, arc.end)?;
        Ok(Self::from_points(
            center,
            start_pos,
            end_pos,
            arc.counter_clockwise,
        ))
    }

    fn from_points(
        center: [f64; 2],
        start_pos: [f64; 2],
        end_pos: [f64; 2],
        counter_clockwise: bool,
    ) -> Option<Self> {
        let radius = (start_pos[0] - center[0]).hypot(start_pos[1] - center[1]);
        if radius <= PARAM_TOLERANCE {
            return None;
        }
        let (start_angle, end_angle, span) =
            arc_sweep(center, start_pos, end_pos, counter_clockwise);
        (span > ANGLE_TOLERANCE).then_some(Self {
            center,
            radius,
            start_angle,
            end_angle,
            span,
            counter_clockwise,
        })
    }

    pub(super) fn tau(&self, point: [f64; 2]) -> f64 {
        sweep_delta(
            self.start_angle,
            normalized_angle(self.center, point),
            self.counter_clockwise,
        )
    }

    pub(super) fn interior_hits(
        &self,
        sketch: &Sketch2D,
        arc_id: SketchEntityId,
        options: SketchIntersectionOptionsV1,
    ) -> Result<Vec<f64>, SketchCurveFailure> {
        let mut splits = Vec::new();
        for hit in collect_intersection_points(sketch, arc_id, options)? {
            let tau = self.tau(hit);
            if tau > ANGLE_TOLERANCE && tau < self.span - ANGLE_TOLERANCE {
                splits.push(tau);
            }
        }
        Ok(splits)
    }

    pub(super) fn sign(&self) -> f64 {
        if self.counter_clockwise { 1.0 } else { -1.0 }
    }

    pub(super) fn point_at_tau(&self, tau: f64) -> [f64; 2] {
        circle_point_at(
            self.center,
            self.radius,
            self.start_angle + self.sign() * tau,
        )
    }
}

fn sketch_point_pos(
    sketch: &Sketch2D,
    owner: SketchEntityId,
    id: SketchEntityId,
) -> Result<[f64; 2], SketchCurveFailure> {
    sketch
        .point(id)
        .map(|p| p.position)
        .map_err(|c| SketchCurveFailure::model(owner, c))
}

pub(super) fn circle_point_at(center: [f64; 2], radius: f64, angle: f64) -> [f64; 2] {
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}

pub(super) fn normalized_angle(center: [f64; 2], point: [f64; 2]) -> f64 {
    (point[1] - center[1])
        .atan2(point[0] - center[0])
        .rem_euclid(TAU)
}

pub(super) fn sweep_delta(start: f64, target: f64, counter_clockwise: bool) -> f64 {
    if counter_clockwise {
        (target - start).rem_euclid(TAU)
    } else {
        (start - target).rem_euclid(TAU)
    }
}

pub(super) fn dedup_sorted(values: &mut Vec<f64>, tolerance: f64) {
    values.sort_by(f64::total_cmp);
    let mut unique: Vec<f64> = Vec::with_capacity(values.len());
    for value in values.iter().copied() {
        if unique
            .last()
            .is_none_or(|previous| (value - previous).abs() > tolerance)
        {
            unique.push(value);
        }
    }
    *values = unique;
}

pub(super) fn dedup_cyclic_angles(angles: &mut Vec<f64>, tolerance: f64) {
    dedup_sorted(angles, tolerance);
    if angles.len() >= 2
        && let (Some(&first), Some(&last)) = (angles.first(), angles.last())
        && (TAU - last + first) <= tolerance
    {
        angles.pop();
    }
}

pub(super) fn bracket_interval(start: f64, end: f64, splits: &[f64], pick: f64) -> (f64, f64) {
    let mut low = start;
    for &split in splits {
        if pick < split {
            return (low, split);
        }
        low = split;
    }
    (low, end)
}

pub(super) fn bracket_cyclic(angles: &[f64], pick: f64) -> (f64, f64) {
    for pair in angles.windows(2) {
        if pick >= pair[0] && pick <= pair[1] {
            return (pair[0], pair[1]);
        }
    }
    let last = angles[angles.len() - 1];
    let first = angles[0];
    (last, first)
}

fn arc_sweep(center: [f64; 2], start: [f64; 2], end: [f64; 2], ccw: bool) -> (f64, f64, f64) {
    let start_angle = normalized_angle(center, start);
    let end_angle = normalized_angle(center, end);
    (
        start_angle,
        end_angle,
        sweep_delta(start_angle, end_angle, ccw),
    )
}
