// SPDX-License-Identifier: GPL-2.0-only
//! A point on a sketch curve becomes free when the user deletes the curve or its sketch (#4430).

use super::{PartDocument, validation_err};
use crate::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_geometry::WorkGeometryEvaluation,
        work_point::{PointAttachment, SketchCurveRef, WorkPointDefinition},
    },
    kernel::body_queries::attached_place::place_on_edge,
};
use oblikovati_foundation::DomainError;

/// The points on sketch curves as they were before an edit of the sketches.
#[derive(Debug, Default)]
pub(super) struct CurvePoints(Vec<CurvePoint>);

#[derive(Debug)]
struct CurvePoint {
    point: FeatureId,
    curve: SketchCurveRef,
    /// The name of the sketch, which the user reads when the curve is gone.
    sketch: String,
    /// None for a point that had no place before the edit.
    place: Option<[f64; 3]>,
}

impl CurvePoints {
    pub(super) fn has(&self, point: FeatureId) -> bool {
        self.0.iter().any(|it| it.point == point)
    }
}

fn on_sketch_curve(definition: &PartFeatureDefinition) -> Option<(SketchCurveRef, f64)> {
    let PartFeatureDefinition::WorkPoint(point) = definition else {
        return None;
    };
    match point.attachment()? {
        PointAttachment::SketchCurve { curve, param } => Some((*curve, *param)),
        _ => None,
    }
}

impl PartDocument {
    /// Keep the places of the points on sketch curves. A part without such a point costs nothing.
    ///
    /// Example: `let points = self.points_on_sketch_curves()?;` before an edit of the sketches.
    pub(super) fn points_on_sketch_curves(&self) -> Result<CurvePoints, DomainError> {
        let features = self.features.features().iter();
        let attached: Vec<_> = features
            .filter_map(|it| Some((it.id(), on_sketch_curve(it.definition())?)))
            .collect();
        if attached.is_empty() {
            return Ok(CurvePoints::default());
        }
        let datums = self.to_eval_snapshot().current_datums();
        let datums = datums.map_err(|cause| validation_err("points on sketch curves", cause))?;
        let points = attached
            .into_iter()
            .map(|(point, (curve, param))| CurvePoint {
                point,
                curve,
                sketch: self.sketch_name(curve),
                place: self.place_on_curve(&datums, curve, param),
            });
        Ok(CurvePoints(points.collect()))
    }

    fn sketch_name(&self, curve: SketchCurveRef) -> String {
        let sketches = &self.sketches;
        let flat = sketches.get(curve.sketch).ok().map(|it| it.name());
        let spatial = || sketches.spatial(curve.sketch)?.name();
        flat.or_else(spatial).unwrap_or("a sketch").to_owned()
    }

    fn place_on_curve(
        &self,
        datums: &WorkGeometryEvaluation,
        curve: SketchCurveRef,
        param: f64,
    ) -> Option<[f64; 3]> {
        let edge = curve.edge(&self.sketches, datums).ok()?;
        place_on_edge(&edge, param).ok().map(|it| it.position)
    }

    /// Give each point without a curve its last place.
    ///
    /// Example: `self.free_points_without_curve(points)?;` after an edit of the sketches.
    pub(super) fn free_points_without_curve(
        &mut self,
        CurvePoints(points): CurvePoints,
    ) -> Result<(), DomainError> {
        for it in points {
            let is_gone = it.curve.number(&self.sketches).is_none();
            let Some(place) = it.place.filter(|_| is_gone) else {
                continue;
            };
            let free = WorkPointDefinition::freed_at(place, &it.sketch);
            let free = free.map_err(|cause| validation_err("free point", cause))?;
            let free = PartFeatureDefinition::WorkPoint(Box::new(free));
            let reads = free.reads();
            let replaced = self.features.replace(it.point, free, reads);
            replaced.map_err(|cause| validation_err("free point", cause))?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "sketch_curve_points_tests.rs"]
mod tests;
