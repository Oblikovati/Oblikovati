// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{FeatureReadFootprint, FeatureReadKey, work_geometry::WorkGeometryEvaluation},
    history::{DocumentSnapshot, ResolvedDocumentSketch},
};

/// Current input borrowed from the document; the axis is re-read from its explicit line or sole centerline.
#[derive(Debug)]
pub struct ResolvedSketchRevolve<'a> {
    pub sketch: ResolvedDocumentSketch<'a>,
    pub selection: &'a SketchPrismSelection,
    pub axis: [[f64; 2]; 2],
    pub angle: f64,
    pub second_angle: Option<f64>,
    pub full: bool,
    pub direction: SketchRevolveDirection,
    pub surface: bool,
    pub thin_feature: Option<ResolvedThinFeature>,
}

impl SketchRevolveDefinition {
    /// Resolve current fully constrained profile, axis, and angle.
    /// Example: `definition.resolve(&snapshot)?` before native construction.
    pub fn resolve<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
    ) -> Result<ResolvedSketchRevolve<'a>, SketchRevolveError> {
        let sketch = snapshot
            .require_resolved_sketch(self.sketch)
            .map_err(|cause| self.decline(SketchRevolveCause::Placement(cause)))?;
        self.resolve_on_sketch(snapshot, sketch)
    }

    /// Resolve current profile, axis, and angle using evaluated Part datums for work-plane sketches.
    /// Example: `definition.resolve_with_datums(&snapshot, &datums)?` before creation.
    pub fn resolve_with_datums<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchRevolve<'a>, SketchRevolveError> {
        let sketch = snapshot
            .require_converged_resolved_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| self.decline(SketchRevolveCause::Placement(cause)))?;
        self.resolve_on_sketch(snapshot, sketch)
    }

    pub(in crate::feature) fn resolve_for_replay<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchRevolve<'a>, SketchRevolveError> {
        let sketch = snapshot
            .require_converged_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| self.decline(SketchRevolveCause::Placement(cause)))?;
        self.resolve_on_sketch(snapshot, sketch)
    }

    fn resolve_angles(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<(f64, Option<f64>), SketchRevolveError> {
        if self.full {
            return Ok((std::f64::consts::TAU, None));
        }
        let primary = self
            .angle
            .resolve(&snapshot.parameters)
            .map_err(|c| self.decline(SketchRevolveCause::Angle(c)))?;
        let secondary = self
            .second_angle
            .map(|v| {
                v.resolve(&snapshot.parameters)
                    .map_err(|c| self.decline(SketchRevolveCause::Angle(c)))
            })
            .transpose()?;
        Ok((primary, secondary))
    }

    fn resolve_thin_feature(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<Option<ResolvedThinFeature>, SketchRevolveError> {
        self.thin_feature
            .map(|spec| spec.resolve(&snapshot.parameters))
            .transpose()
            .map_err(|c| self.decline(SketchRevolveCause::Definition(c)))
    }

    fn resolve_on_sketch<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        sketch: ResolvedDocumentSketch<'a>,
    ) -> Result<ResolvedSketchRevolve<'a>, SketchRevolveError> {
        let axis =
            current_axis(sketch.sketch.geometry(), self.axis).map_err(|c| self.decline(c))?;
        let (angle, second_angle) = self.resolve_angles(snapshot)?;
        let thin_feature = self.resolve_thin_feature(snapshot)?;
        Ok(self.build_resolved(sketch, axis, (angle, second_angle), thin_feature))
    }

    fn build_resolved<'a>(
        &'a self,
        sketch: ResolvedDocumentSketch<'a>,
        axis: [[f64; 2]; 2],
        (angle, second_angle): (f64, Option<f64>),
        thin_feature: Option<ResolvedThinFeature>,
    ) -> ResolvedSketchRevolve<'a> {
        ResolvedSketchRevolve {
            sketch,
            selection: &self.selection,
            axis,
            angle,
            second_angle,
            full: self.full,
            direction: self.direction,
            surface: self.surface,
            thin_feature,
        }
    }

    fn collect_own_read_keys(&self, keys: &mut std::collections::BTreeSet<FeatureReadKey>) {
        keys.insert(FeatureReadKey::Sketch(self.sketch.0));
        keys.extend(self.angle.parameter_id().map(FeatureReadKey::Parameter));
        let second = self.second_angle.and_then(DatumAngle::parameter_id);
        keys.extend(second.map(FeatureReadKey::Parameter));
        if let Some((_, _, source)) = self.boolean_target() {
            keys.insert(FeatureReadKey::Feature(source));
        }
        if let Some(thin) = self.thin_feature {
            thin.collect_reads(keys);
        }
    }

    /// Attribute sketch, Boolean target, and angle dependencies; example: `definition.reads(&snapshot)?`.
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, SketchRevolveError> {
        let part = snapshot.to_part_eval_snapshot();
        let sketch = part
            .sketches
            .get(self.sketch)
            .map_err(|c| self.decline(SketchRevolveCause::Sketch(c)))?;
        let mut keys = sketch.read_footprint().keys().clone();
        self.collect_own_read_keys(&mut keys);
        let unattributed = sketch.read_footprint().has_unattributed_reads();
        Ok(FeatureReadFootprint::new(keys, unattributed))
    }
}

fn axis_endpoints(
    geometry: &crate::sketch::Sketch2D,
    explicit: Option<SketchEntityId>,
) -> Result<[SketchEntityId; 2], SketchRevolveCause> {
    match explicit {
        Some(entity) => Ok(geometry
            .line(entity)
            .map_err(SketchRevolveCause::Sketch)?
            .endpoints),
        None => geometry
            .centerline_axis()
            .map_err(SketchRevolveCause::Sketch)?
            .map(|line| line.endpoints)
            .ok_or_else(|| {
                SketchRevolveCause::Definition(
                    "revolve centerline: expected exactly one owned centerline".into(),
                )
            }),
    }
}

fn current_axis(
    geometry: &crate::sketch::Sketch2D,
    explicit: Option<SketchEntityId>,
) -> Result<[[f64; 2]; 2], SketchRevolveCause> {
    let [a, b] = axis_endpoints(geometry, explicit)?;
    let first = geometry
        .point(a)
        .map_err(SketchRevolveCause::Sketch)?
        .position;
    let second = geometry
        .point(b)
        .map_err(SketchRevolveCause::Sketch)?
        .position;
    Ok([first, second])
}
