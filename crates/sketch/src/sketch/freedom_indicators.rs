// SPDX-License-Identifier: GPL-2.0-only
//! Local degrees-of-freedom display indicators derived from the sketch Jacobian.
use super::entity_geometry::{self, OwnedSketchGeometry};
use super::{
    Sketch2D, SketchEntityId, SketchError, SketchMovementOptions, SketchPoint2D, grounded,
    variables::SketchVariable,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::{
    diagnostics::coordinate_freedoms,
    nonlinear::SolveError,
    residual::{ResidualEvaluation, evaluate_residuals},
};
use std::collections::BTreeSet;

/// Motion class visualized by one red freedom glyph on the active sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreedomIndicatorKind {
    Translation,
    Rotation,
}

/// One freedom indicator in sketch coordinates (document working units).
#[derive(Clone, Debug, PartialEq)]
pub struct SketchFreedomIndicator {
    pub entity: SketchEntityId,
    pub kind: FreedomIndicatorKind,
    pub position: [f64; 2],
    pub axes: Vec<[f64; 2]>,
}

const ROTATION_NULLSPACE_TOLERANCE: f64 = 1e-6;

impl Sketch2D {
    /// Compute local translation and rotation freedom indicators for display overlays.
    /// Example: `sketch.freedom_indicators(&parameters, &anchors, Default::default())?;`.
    pub fn freedom_indicators(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        options: SketchMovementOptions,
    ) -> Result<Vec<SketchFreedomIndicator>, SketchError> {
        let prepared = grounded::prepare(self, parameters, anchors)?;
        let evaluated = evaluate_residuals(&prepared.values, &prepared.blocks())
            .map_err(|cause| super::source::source_failure(&prepared.origins, cause.into()))?;
        let active_free = coordinate_freedoms(
            &evaluated,
            options.rank_tolerance,
            options.squared_freedom_tolerance,
        )
        .map_err(SolveError::from)?;
        let free = prepared.restore_freedoms(&active_free)?;
        let active_slots = prepared.active_slots();
        let shapes = entity_geometry::catalogue(self);
        let mut emitted_points = BTreeSet::new();
        let mut indicators = Vec::new();
        for id in self.entity_ids() {
            let Some(shape) = shapes.get(id).copied() else {
                continue;
            };
            collect_shape_indicators(
                self,
                shape,
                &free,
                &evaluated,
                &active_slots,
                &mut emitted_points,
                &mut indicators,
            )?;
        }
        Ok(indicators)
    }
}

fn collect_shape_indicators(
    sketch: &Sketch2D,
    shape: OwnedSketchGeometry<'_>,
    free: &[bool],
    evaluated: &ResidualEvaluation,
    active_slots: &[Option<usize>],
    emitted_points: &mut BTreeSet<SketchEntityId>,
    indicators: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    for point_id in shape.points() {
        if emitted_points.insert(point_id) {
            push_point_indicator(sketch, point_id, free, indicators)?;
        }
    }
    match shape {
        OwnedSketchGeometry::Line(line) => {
            push_line_indicators(sketch, line, free, evaluated, active_slots, indicators)?;
        }
        OwnedSketchGeometry::Circle(circle) => {
            let radius_col = sketch.variable_column(SketchVariable::Radius(circle.id))?;
            if free.get(radius_col).copied().unwrap_or(false) && circle.radius > 1e-9 {
                let center = sketch.point(circle.center)?.position;
                indicators.push(SketchFreedomIndicator {
                    entity: circle.id,
                    kind: FreedomIndicatorKind::Translation,
                    position: [center[0] + circle.radius, center[1]],
                    axes: vec![[1.0, 0.0]],
                });
            }
        }
        OwnedSketchGeometry::Ellipse(ellipse) => {
            let center = sketch.point(ellipse.center())?.position;
            let orient_col = sketch.variable_column(SketchVariable::Ellipse {
                ellipse: ellipse.id(),
                component: super::ellipse::variables::EllipseComponent::Orientation,
            })?;
            if free.get(orient_col).copied().unwrap_or(false) {
                indicators.push(SketchFreedomIndicator {
                    entity: ellipse.id(),
                    kind: FreedomIndicatorKind::Rotation,
                    position: center,
                    axes: vec![[1.0, 0.0]],
                });
            }
        }
        _ => {}
    }
    Ok(())
}

fn push_point_indicator(
    sketch: &Sketch2D,
    point_id: SketchEntityId,
    free: &[bool],
    indicators: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    let point = sketch.point(point_id)?;
    let cx = sketch.variable_column(SketchVariable::Coordinate {
        point: point_id,
        axis: 0,
    })?;
    let cy = sketch.variable_column(SketchVariable::Coordinate {
        point: point_id,
        axis: 1,
    })?;
    let mut axes = Vec::new();
    if free.get(cx).copied().unwrap_or(false) {
        axes.push([1.0, 0.0]);
    }
    if free.get(cy).copied().unwrap_or(false) {
        axes.push([0.0, 1.0]);
    }
    if !axes.is_empty() {
        indicators.push(SketchFreedomIndicator {
            entity: point_id,
            kind: FreedomIndicatorKind::Translation,
            position: point.position,
            axes,
        });
    }
    Ok(())
}

fn push_line_indicators(
    sketch: &Sketch2D,
    line: super::SketchLine2D,
    free: &[bool],
    evaluated: &ResidualEvaluation,
    active_slots: &[Option<usize>],
    indicators: &mut Vec<SketchFreedomIndicator>,
) -> Result<(), SketchError> {
    let [start_id, end_id] = line.endpoints;
    let p0 = sketch.point(start_id)?.position;
    let p1 = sketch.point(end_id)?.position;
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= 1e-9 {
        return Ok(());
    }
    let normal = [-dy / len, dx / len];
    let mid = [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5];
    let cx0 = sketch.variable_column(SketchVariable::Coordinate {
        point: start_id,
        axis: 0,
    })?;
    let cy0 = sketch.variable_column(SketchVariable::Coordinate {
        point: start_id,
        axis: 1,
    })?;
    let cx1 = sketch.variable_column(SketchVariable::Coordinate {
        point: end_id,
        axis: 0,
    })?;
    let cy1 = sketch.variable_column(SketchVariable::Coordinate {
        point: end_id,
        axis: 1,
    })?;
    let f0x = free.get(cx0).copied().unwrap_or(false);
    let f0y = free.get(cy0).copied().unwrap_or(false);
    let f1x = free.get(cx1).copied().unwrap_or(false);
    let f1y = free.get(cy1).copied().unwrap_or(false);
    let normal_free =
        (normal[0].abs() > 1e-6 && (f0x || f1x)) || (normal[1].abs() > 1e-6 && (f0y || f1y));
    if normal_free {
        indicators.push(SketchFreedomIndicator {
            entity: line.id,
            kind: FreedomIndicatorKind::Translation,
            position: mid,
            axes: vec![normal],
        });
    }
    let rot_deltas = if !f0x && !f0y && (f1x || f1y) {
        vec![(cx1, normal[0]), (cy1, normal[1])]
    } else if !f1x && !f1y && (f0x || f0y) {
        vec![(cx0, normal[0]), (cy0, normal[1])]
    } else if f0x || f0y || f1x || f1y {
        vec![
            (cx0, normal[0]),
            (cy0, normal[1]),
            (cx1, -normal[0]),
            (cy1, -normal[1]),
        ]
    } else {
        Vec::new()
    };
    if !rot_deltas.is_empty() && is_nullspace_direction(evaluated, active_slots, &rot_deltas) {
        indicators.push(SketchFreedomIndicator {
            entity: line.id,
            kind: FreedomIndicatorKind::Rotation,
            position: mid,
            axes: vec![normal],
        });
    }
    Ok(())
}

fn is_nullspace_direction(
    evaluated: &ResidualEvaluation,
    active_slots: &[Option<usize>],
    deltas: &[(usize, f64)],
) -> bool {
    let mut active_deltas = Vec::with_capacity(deltas.len());
    for &(col, delta) in deltas {
        if delta.abs() <= 1e-12 {
            continue;
        }
        let Some(Some(slot)) = active_slots.get(col) else {
            return false;
        };
        active_deltas.push((*slot, delta));
    }
    if active_deltas.is_empty() {
        return false;
    }
    for row in evaluated.jacobian() {
        let norm_sq: f64 = row.iter().map(|v| v * v).sum();
        if norm_sq <= 1e-24 {
            continue;
        }
        let dot: f64 = active_deltas
            .iter()
            .filter_map(|&(slot, delta)| row.get(slot).map(|v| v * delta))
            .sum();
        if dot.abs() > ROTATION_NULLSPACE_TOLERANCE * norm_sq.sqrt() {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch::{PlanarConstraint, SketchConstraintId};
    use crate::units::UnitsOfMeasure;

    #[test]
    fn constrained_rectangle_emits_corner_and_midpoint_translations_only() {
        let mut sketch = Sketch2D::default();
        let corners = [
            SketchEntityId(1),
            SketchEntityId(2),
            SketchEntityId(3),
            SketchEntityId(4),
        ];
        let coords = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
        for (id, pos) in corners.into_iter().zip(coords) {
            sketch.add_point(id, pos).unwrap();
        }
        let lines = [
            (SketchEntityId(5), [corners[0], corners[1]], true),
            (SketchEntityId(6), [corners[1], corners[2]], false),
            (SketchEntityId(7), [corners[2], corners[3]], true),
            (SketchEntityId(8), [corners[3], corners[0]], false),
        ];
        for (idx, (id, endpoints, horizontal)) in lines.into_iter().enumerate() {
            sketch.add_line(id, endpoints).unwrap();
            let relation = if horizontal {
                PlanarConstraint::Horizontal { points: endpoints }
            } else {
                PlanarConstraint::Vertical { points: endpoints }
            };
            sketch
                .add_constraint(SketchConstraintId((idx + 1) as u64), relation)
                .unwrap();
        }
        let params = ParameterCollection::new(UnitsOfMeasure::default());
        let indicators = sketch
            .freedom_indicators(&params, &[], Default::default())
            .unwrap();
        let translations = indicators
            .iter()
            .filter(|i| i.kind == FreedomIndicatorKind::Translation)
            .count();
        let rotations = indicators
            .iter()
            .filter(|i| i.kind == FreedomIndicatorKind::Rotation)
            .count();
        assert_eq!(translations, 8);
        assert_eq!(rotations, 0);
    }

    #[test]
    fn oblique_line_emits_rotation_and_translation_indicators() {
        let mut sketch = Sketch2D::default();
        let p0 = SketchEntityId(1);
        let p1 = SketchEntityId(2);
        let line = SketchEntityId(3);
        sketch.add_point(p0, [3.0, 0.0]).unwrap();
        sketch.add_point(p1, [4.0, 0.3]).unwrap();
        sketch.add_line(line, [p0, p1]).unwrap();
        let params = ParameterCollection::new(UnitsOfMeasure::default());
        let indicators = sketch
            .freedom_indicators(&params, &[], Default::default())
            .unwrap();
        assert!(
            indicators
                .iter()
                .any(|i| i.kind == FreedomIndicatorKind::Translation)
        );
        assert!(
            indicators
                .iter()
                .any(|i| i.kind == FreedomIndicatorKind::Rotation)
        );
    }
}
